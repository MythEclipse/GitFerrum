use std::io::Read;

use base64::Engine;
use std::time::Duration;

use laravel::http::{Response, StatusCode, header};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::git::transport::receive_pack::{self, BranchRule, PushPolicy};
use crate::git::transport::upload_pack;
use crate::git::{GitError, blocking, engine, storage};
use crate::models::{BranchProtection, PersonalAccessToken, Repository, RepositoryRole, Runner, User};
use crate::webhooks;

#[laravel::query]
pub struct ServiceQuery {
    pub service: Option<String>,
}

const UPLOAD_PACK: &str = "git-upload-pack";
const RECEIVE_PACK: &str = "git-receive-pack";

/// `GET /{owner}/{repository}.git/info/refs?service=...`: the Smart HTTP service discovery.
pub async fn info_refs(
    Params((owner, repository)): Params<(String, String)>,
    Query(query): Query<ServiceQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(name) = repository_name(&repository) else {
        return Ok(not_found());
    };
    let Some(service) = query.service.as_deref() else {
        return Ok((StatusCode::BAD_REQUEST, "A service query parameter is required").into_response());
    };

    let Some((row, _)) = Repository::lookup(&owner, name).await? else {
        return Ok(not_found());
    };
    let user = authenticate(&request).await?;

    match service {
        UPLOAD_PACK => {
            if !row.can_read(user.as_ref()).await? && !runner_can_read(&request, &row).await? {
                return Ok(access_denied(user.is_none()));
            }
            let wants_v2 = upload_pack::wants_v2(request.header("git-protocol"));
            let (owner_id, repository_id) = (row.owner_id, row.id);
            let body = blocking(move || {
                if wants_v2 {
                    return Ok(upload_pack::advertise());
                }
                let root = storage::root();
                let repo = engine::open(&root, owner_id, repository_id)?;

                upload_pack::advertise_v1(&repo)
            })
            .await?;

            Ok(git_response("application/x-git-upload-pack-advertisement", body))
        }
        RECEIVE_PACK => {
            if user.is_none() {
                return Ok(unauthorized());
            }
            if row.is_archived() || !row.can_write(user.as_ref()).await? {
                return Ok(forbidden());
            }

            let owner_id = row.owner_id;
            let repository_id = row.id;
            let body = blocking(move || {
                let root = storage::root();
                let repo = engine::open(&root, owner_id, repository_id)?;

                receive_pack::advertise(&repo)
            })
            .await?;

            Ok(git_response("application/x-git-receive-pack-advertisement", body))
        }
        _ => Ok((StatusCode::FORBIDDEN, "Unsupported service").into_response()),
    }
}

/// `POST /{owner}/{repository}.git/git-upload-pack`: answers a fetch (protocol v2).
pub async fn upload_pack(
    Params((owner, repository)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    crate::metrics::get().inc_upload_pack();
    let Some(name) = repository_name(&repository) else {
        return Ok(not_found());
    };
    let Some((row, _)) = Repository::lookup(&owner, name).await? else {
        return Ok(not_found());
    };
    let user = authenticate(&request).await?;
    if !row.can_read(user.as_ref()).await? && !runner_can_read(&request, &row).await? {
        return Ok(access_denied(user.is_none()));
    }

    let body = read_body(request).await?;
    let response = blocking(move || {
        let root = storage::root();
        let repo = engine::open(&root, row.owner_id, row.id)?;

        upload_pack::handle_any(&repo, &body)
    })
    .await?;

    Ok(git_response("application/x-git-upload-pack-result", response))
}

/// `POST /{owner}/{repository}.git/git-receive-pack`: processes a push.
pub async fn receive_pack(
    Params((owner, repository)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    crate::metrics::get().inc_receive_pack();
    let Some(name) = repository_name(&repository) else {
        return Ok(not_found());
    };
    let Some((mut row, _)) = Repository::lookup(&owner, name).await? else {
        return Ok(not_found());
    };
    let user = authenticate(&request).await?;
    let Some(user) = user else {
        return Ok(unauthorized());
    };
    if row.is_archived() || !row.can_write(Some(&user)).await? {
        return Ok(forbidden());
    }
    let username = user.username.clone();

    let admin = row
        .role_for(Some(&user))
        .await?
        .is_some_and(|role| role >= RepositoryRole::Admin);
    let policy = PushPolicy {
        admin,
        rules: BranchProtection::query()
            .filter(BranchProtection::repository_id.eq(row.id))
            .get()
            .await?
            .into_iter()
            .map(|protection| BranchRule {
                pattern: protection.pattern,
                restrict_pushes: protection.restrict_pushes,
                allow_deletions: protection.allow_deletions,
            })
            .collect(),
    };

    let quota_mb = crate::settings::get_int(crate::settings::MAX_REPOSITORY_STORAGE_MB, 0).await?;
    if let Some(limit) = crate::quotas::limit_bytes(quota_mb) {
        let (owner_id, repository_id) = (row.owner_id, row.id);
        let used = blocking(move || {
            let root = storage::root();
            let path = storage::repository_path(&root, owner_id, repository_id);

            Ok(crate::quotas::directory_usage(&path).0)
        })
        .await?;
        if used >= limit {
            return Ok((StatusCode::PAYLOAD_TOO_LARGE, "Repository storage quota exceeded.").into_response());
        }
    }

    let body = read_body(request).await?;
    let (owner_id, repository_id) = (row.owner_id, row.id);
    let log_message = format!("push by {username}");
    let push = blocking(move || {
        let root = storage::root();
        let _lock = storage::RepositoryLock::acquire(&root, owner_id, repository_id, Duration::from_secs(10))?;
        let path = storage::repository_path(&root, owner_id, repository_id);

        receive_pack::handle(&path, &body, &log_message, &policy)
    })
    .await?;

    if !push.updated.is_empty() {
        let now: Timestamp = laravel::now().into();
        update!(row { pushed_at: now }).await?;
        webhooks::dispatch(&row, &user, "push", serde_json::json!({ "refs": push.updated })).await?;
        crate::http::handlers::workflows::dispatch_push(&row, &user, &push.updated).await?;
    }

    Ok(git_response("application/x-git-receive-pack-result", push.report))
}

pub(crate) fn repository_name(segment: &str) -> Option<&str> {
    segment
        .strip_suffix(".git")
        .filter(|name| !name.is_empty() && !name.contains('/'))
}

pub(crate) async fn read_body(mut request: Request) -> laravel::Result<Vec<u8>> {
    request.load_input().await?;
    let body = request.content().map(|bytes| bytes.to_vec()).unwrap_or_default();

    decode_body(&body, request.header("content-encoding")).map_err(Into::into)
}

fn decode_body(body: &[u8], encoding: Option<&str>) -> Result<Vec<u8>, GitError> {
    let encoding = encoding.unwrap_or_default().trim().to_ascii_lowercase();

    match encoding.as_str() {
        "" | "identity" => Ok(body.to_vec()),
        "gzip" | "x-gzip" => {
            let mut decoded = Vec::new();
            flate2::read::GzDecoder::new(body)
                .read_to_end(&mut decoded)
                .map_err(|_| GitError::invalid("the gzipped request body is malformed"))?;

            Ok(decoded)
        }
        other => Err(GitError::invalid(format!("unsupported content encoding `{other}`"))),
    }
}

/// Resolves HTTP Basic credentials to a user: the password may be a personal access token or
/// the account's own password. Suspended accounts can't authenticate.
pub(crate) async fn authenticate(request: &Request) -> laravel::Result<Option<User>> {
    let Some(value) = request.header("authorization") else {
        return Ok(None);
    };
    let Some(encoded) = value.strip_prefix("Basic ").or_else(|| value.strip_prefix("basic ")) else {
        return Ok(None);
    };
    let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(encoded.trim()) else {
        return Ok(None);
    };
    let Ok(credentials) = String::from_utf8(decoded) else {
        return Ok(None);
    };
    let Some((username, password)) = credentials.split_once(':') else {
        return Ok(None);
    };

    let Some(user) = User::first_where(User::username.eq(username.trim())).await? else {
        return Ok(None);
    };
    if user.is_deleted() {
        return Ok(None);
    }
    if user.is_suspended() {
        return Ok(None);
    }

    if let Some(token) = PersonalAccessToken::find_valid(password).await? {
        if token.user_id != user.id {
            return Ok(None);
        }
        token.touch_last_used().await?;

        return Ok(Some(user));
    }

    if let Some(hash) = &user.password
        && laravel::hash::check(password, hash).await
    {
        return Ok(Some(user));
    }

    Ok(None)
}

/// A runner's own bearer token grants read-only Git access to its one repository, so the
/// bundled runner can check out the commit it is building.
async fn runner_can_read(request: &Request, repository: &Repository) -> laravel::Result<bool> {
    let Some(value) = request.header("authorization") else {
        return Ok(false);
    };
    let Some(token) = value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer ")) else {
        return Ok(false);
    };

    Ok(Runner::find_by_token(token.trim())
        .await?
        .is_some_and(|runner| runner.repository_id == repository.id))
}

fn git_response(content_type: &'static str, body: Vec<u8>) -> Response {
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, header::HeaderValue::from_static(content_type));
    headers.insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-cache"));

    response
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "Repository not found").into_response()
}

/// `401` challenges git clients to send Basic credentials; `404` keeps private repositories
/// from revealing that they exist.
fn access_denied(unauthenticated: bool) -> Response {
    if unauthenticated { unauthorized() } else { not_found() }
}

fn unauthorized() -> Response {
    let mut response = (StatusCode::UNAUTHORIZED, "Authentication required").into_response();
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static("Basic realm=\"GitFerrum\", charset=\"UTF-8\""),
    );

    response
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, "You do not have write access to this repository").into_response()
}
