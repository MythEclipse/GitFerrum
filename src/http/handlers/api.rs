use laravel::http::{Response, StatusCode};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;
use serde_json::json;

use crate::git::browse;
use crate::git::{self, engine, storage};
use crate::models::{CommitState, Owner, PersonalAccessToken, Repository, User, Visibility};
use crate::statuses;

const PER_PAGE: usize = 25;

#[laravel::query]
pub struct CommitQuery {
    pub reference: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
pub struct UserPayload {
    pub id: u64,
    pub username: String,
    pub name: String,
    pub bio: Option<String>,
    pub created_at: Timestamp,
}

impl From<&User> for UserPayload {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            username: user.username.clone(),
            name: user.name.clone(),
            bio: user.bio.clone(),
            created_at: user.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct RepositoryPayload {
    pub id: u64,
    pub owner: String,
    pub name: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    pub default_branch: String,
    pub archived: bool,
    pub pushed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub clone_url: String,
    pub web_url: String,
}

fn repository_payload(repository: &Repository, owner: &Owner) -> RepositoryPayload {
    RepositoryPayload {
        id: repository.id,
        owner: owner.username().to_owned(),
        name: repository.name.clone(),
        description: repository.description.clone(),
        visibility: repository.visibility,
        default_branch: repository.default_branch.clone(),
        archived: repository.is_archived(),
        pushed_at: repository.pushed_at,
        created_at: repository.created_at,
        updated_at: repository.updated_at,
        clone_url: format!("/{}/{}.git", owner.username(), repository.name),
        web_url: format!("/{}/{}", owner.username(), repository.name),
    }
}

/// Resolves a personal access token from `Authorization: Bearer`, the API's credential.
pub(crate) async fn authenticate(request: &Request) -> laravel::Result<Option<User>> {
    let Some(value) = request.header("authorization") else {
        return Ok(None);
    };
    let Some(token) = value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer ")) else {
        return Ok(None);
    };
    let Some(token) = PersonalAccessToken::find_valid(token.trim()).await? else {
        return Ok(None);
    };
    let Some(user) = User::first_where(User::id.eq(token.user_id)).await? else {
        return Ok(None);
    };
    if user.is_suspended() || user.is_deleted() {
        return Ok(None);
    }
    token.touch_last_used().await?;

    Ok(Some(user))
}

pub(crate) fn unauthenticated() -> Response {
    (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Unauthenticated." }))).into_response()
}

pub(crate) fn not_found() -> Response {
    (StatusCode::NOT_FOUND, Json(json!({ "message": "Not found." }))).into_response()
}

pub(crate) fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({ "message": "Forbidden." }))).into_response()
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateCommitStatus {
    pub state: CommitState,
    #[validate(required, max_length(100))]
    pub context: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    #[validate(max_length(500))]
    pub target_url: Option<String>,
}

/// `POST /api/repositories/{owner}/{repository}/statuses/{sha}`: a token with write access
/// reports a status (for example a CI job result) for one context of a commit.
pub async fn create_status(
    Params((owner, name, sha)): Params<(String, String, String)>,
    valid: ValidRequest<CreateCommitStatus>,
) -> laravel::Result<Response> {
    let (form, request) = valid.into_parts();
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(not_found());
    };
    if repository.is_archived() {
        return Ok(forbidden());
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(forbidden());
    }
    let sha = sha.to_lowercase();
    if sha.len() != 40 || !sha.chars().all(|character| character.is_ascii_hexdigit()) {
        invalid!(sha => "A full 40-character commit id is required.");
    }
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let wanted = sha.clone();
    let exists = git::blocking(move || {
        let root = storage::root();
        let repo = engine::open(&root, owner_id, repository_id)?;
        Ok(engine::resolve_commit(&repo, &wanted)?.is_some())
    })
    .await?;
    if !exists {
        invalid!(sha => "That commit is not in this repository.");
    }
    statuses::record(
        &repository.id,
        &sha,
        &form.context,
        form.state,
        form.description.as_deref(),
        form.target_url.as_deref(),
        Some(user.id),
    )
    .await?;

    Ok(Json(json!({
        "sha": sha,
        "context": form.context,
        "state": form.state,
        "description": form.description,
        "target_url": form.target_url,
    }))
    .into_response())
}

/// `GET /api/repositories/{owner}/{repository}/commits/{sha}/statuses`: the combined state and
/// individual statuses reported for a commit.
pub async fn commit_statuses(
    Params((owner, name, sha)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };
    let sha = sha.to_lowercase();
    let combined = statuses::combined(&repository.id, &sha).await?;

    Ok(Json(json!({
        "sha": sha,
        "state": combined.state,
        "state_label": combined.state_label,
        "statuses": combined.statuses,
    }))
    .into_response())
}

pub async fn user(request: Request) -> laravel::Result<Response> {
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };

    Ok(Json(json!({
        "user": UserPayload::from(&user),
        "email": user.email,
        "is_admin": user.is_admin,
    }))
    .into_response())
}

pub async fn show_user(Params(username): Params<String>) -> laravel::Result<Response> {
    let Some(user) = User::first_where(User::username.eq(&username)).await? else {
        return Ok(not_found());
    };

    Ok(Json(UserPayload::from(&user)).into_response())
}

pub async fn user_repositories(Params(username): Params<String>) -> laravel::Result<Response> {
    let Some(owner) = User::first_where(User::username.eq(&username)).await? else {
        return Ok(not_found());
    };
    let repositories = Repository::query()
        .filter(
            Repository::owner_id.eq(owner.id)
                & Repository::organization_id.is_null()
                & Repository::visibility.eq(Visibility::Public),
        )
        .order_by(Repository::updated_at.desc())
        .order_by(Repository::id.desc())
        .get()
        .await?;
    let owner = Owner::User(owner);
    let payload: Vec<RepositoryPayload> = repositories
        .iter()
        .map(|repository| repository_payload(repository, &owner))
        .collect();

    Ok(Json(payload).into_response())
}

pub(crate) async fn visible_repository(
    request: &Request,
    owner: &str,
    name: &str,
) -> laravel::Result<Option<(Repository, Owner)>> {
    let Some((repository, owner)) = Repository::lookup(owner, name).await? else {
        return Ok(None);
    };
    let user = authenticate(request).await?;
    if !repository.can_read(user.as_ref()).await? {
        return Ok(None);
    }

    Ok(Some((repository, owner)))
}

pub async fn show_repository(
    Params((owner, name)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    Ok(Json(repository_payload(&repository, &owner)).into_response())
}

pub async fn branches(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let branches = git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;

        Ok(engine::branches(&repo)?
            .into_iter()
            .map(|branch| json!({ "name": branch.short_name, "target": branch.target.to_string() }))
            .collect::<Vec<_>>())
    })
    .await?;

    Ok(Json(json!({ "default_branch": repository.default_branch, "branches": branches })).into_response())
}

pub async fn tags(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let tags = git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;

        Ok(engine::tags(&repo)?
            .into_iter()
            .map(|tag| {
                json!({
                    "name": tag.short_name,
                    "target": tag.target.to_string(),
                    "peeled": tag.peeled.map(|peeled| peeled.to_string()),
                })
            })
            .collect::<Vec<_>>())
    })
    .await?;

    Ok(Json(json!({ "tags": tags })).into_response())
}

pub async fn commits(
    Params((owner, name)): Params<(String, String)>,
    Query(query): Query<CommitQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let reference = query.reference.unwrap_or_else(|| repository.default_branch.clone());
    let offset = (query.page as usize - 1) * PER_PAGE;

    let data = git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let Some(commit) = engine::resolve_commit(&repo, &reference)? else {
            return Ok(None);
        };
        let (commits, has_more) = browse::history(&repo, commit, offset, PER_PAGE)?;

        Ok(Some((commits, has_more)))
    })
    .await?;

    let Some((commits, has_more)) = data else {
        return Ok(not_found());
    };
    let commits: Vec<serde_json::Value> = commits
        .into_iter()
        .map(|commit| {
            json!({
                "id": commit.id,
                "short_id": commit.short_id,
                "title": commit.title,
                "message": commit.message,
                "author": commit.author,
                "committer": commit.committer,
                "parents": commit.parents,
                "tree": commit.tree,
                "web_url": format!("/{}/{}/commit/{}", owner, name, commit.id),
            })
        })
        .collect();

    Ok(Json(json!({ "commits": commits, "page": query.page, "has_more": has_more })).into_response())
}

pub async fn openapi() -> Json<serde_json::Value> {
    let mut document = json!({
        "openapi": "3.1.0",
        "info": {
            "title": "GitFerrum API",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "components": {
            "securitySchemes": {
                "bearerAuth": { "type": "http", "scheme": "bearer" }
            }
        },
        "paths": {
            "/api/user": { "get": { "summary": "The authenticated user", "security": [{ "bearerAuth": [] }] } },
            "/api/users/{username}": { "get": { "summary": "A public user profile" } },
            "/api/users/{username}/repositories": { "get": { "summary": "A user's public repositories" } },
            "/api/repositories/{owner}/{repository}": { "get": { "summary": "Repository metadata" } },
            "/api/repositories/{owner}/{repository}/branches": { "get": { "summary": "Branches" } },
            "/api/repositories/{owner}/{repository}/tags": { "get": { "summary": "Tags" } },
            "/api/repositories/{owner}/{repository}/commits": {
                "get": {
                    "summary": "Commit history",
                    "parameters": [
                        { "name": "reference", "in": "query", "schema": { "type": "string" } },
                        { "name": "page", "in": "query", "schema": { "type": "integer", "minimum": 1 } }
                    ]
                }
            },
            "/api/repositories/{owner}/{repository}/commits/{sha}/statuses": {
                "get": { "summary": "Combined commit state and the individual statuses for a commit" }
            },
            "/api/repositories/{owner}/{repository}/actions/workflows/{workflow}/dispatches": {
                "post": { "summary": "Dispatch a manual workflow run from an external system (write access required)", "security": [{ "bearerAuth": [] }] }
            },
            "/api/repositories/{owner}/{repository}/runners": {
                "get": { "summary": "List runners (write access required)", "security": [{ "bearerAuth": [] }] },
                "post": { "summary": "Register a runner, returning its token once (write access required)", "security": [{ "bearerAuth": [] }] }
            },
            "/api/repositories/{owner}/{repository}/runners/{runner}": {
                "delete": { "summary": "Revoke a runner (write access required)", "security": [{ "bearerAuth": [] }] }
            },
            "/api/runner/jobs/claim": { "post": { "summary": "Runner agent: claim the oldest queued job (204 when none)" } },
            "/api/runner/jobs/{job}/logs": { "post": { "summary": "Runner agent: append a log chunk to a running job" } },
            "/api/runner/jobs/{job}/complete": { "post": { "summary": "Runner agent: report a job result (success or failure)" } },
            "/api/repositories/{owner}/{repository}/packages": {
                "get": { "summary": "Packages with their versions" }
            },
            "/api/repositories/{owner}/{repository}/packages/{package}/{version}": {
                "get": { "summary": "Download one package version", "parameters": [
                    { "name": "package", "in": "path", "schema": { "type": "string" } },
                    { "name": "version", "in": "path", "schema": { "type": "string" } }
                ] },
                "put": {
                    "summary": "Upload a package version (write access required)",
                    "security": [{ "bearerAuth": [] }],
                    "parameters": [
                        { "name": "package", "in": "path", "schema": { "type": "string" } },
                        { "name": "version", "in": "path", "schema": { "type": "string" } },
                        { "name": "filename", "in": "query", "schema": { "type": "string" } }
                    ]
                },
                "delete": { "summary": "Delete a package version (write access required)", "security": [{ "bearerAuth": [] }] }
            },
            "/api/repositories/{owner}/{repository}/statuses/{sha}": {
                "post": {
                    "summary": "Report a commit status (write access required)",
                    "security": [{ "bearerAuth": [] }],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "type": "object",
                                    "required": ["context", "state"],
                                    "properties": {
                                        "state": { "type": "string", "enum": ["pending", "success", "failure", "error"] },
                                        "context": { "type": "string", "maxLength": 100 },
                                        "description": { "type": "string", "maxLength": 1000 },
                                        "target_url": { "type": "string", "maxLength": 500 }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    if let Some(paths) = document.get_mut("paths").and_then(|value| value.as_object_mut()) {
        paths.insert(
            "/v2/".into(),
            json!({ "get": { "summary": "Container registry API version check" } }),
        );
        paths.insert(
            "/v2/{owner}/{repository}/blobs/{digest}".into(),
            json!({ "get": { "summary": "Download a container blob by sha256 digest" } }),
        );
        paths.insert(
            "/v2/{owner}/{repository}/blobs/uploads/".into(),
            json!({ "post": { "summary": "Start a container blob upload (Basic token, write access)" } }),
        );
        paths.insert(
            "/v2/{owner}/{repository}/blobs/uploads/{token}".into(),
            json!({
                "patch": { "summary": "Append bytes to a container blob upload" },
                "put": { "summary": "Finish a blob upload with ?digest=sha256:..." }
            }),
        );
        paths.insert(
            "/v2/{owner}/{repository}/manifests/{reference}".into(),
            json!({
                "get": { "summary": "Get a container manifest by tag or digest" },
                "put": { "summary": "Store a container manifest (Basic token, write access)" }
            }),
        );
        paths.insert(
            "/v2/{owner}/{repository}/tags/list".into(),
            json!({ "get": { "summary": "List container tags" } }),
        );
        paths.insert(
            "/api/npm/{owner}/{repository}/{package}".into(),
            json!({
                "get": { "summary": "npm packument (versions with tarball URL, shasum, integrity)" },
                "put": { "summary": "npm publish (write token; versions metadata plus base64 tarball attachment)" }
            }),
        );
        paths.insert(
            "/api/npm/{owner}/{repository}/{package}/-/{filename}".into(),
            json!({ "get": { "summary": "Download an npm tarball" } }),
        );
        paths.insert(
            "/api/composer/{owner}/{repository}/packages.json".into(),
            json!({ "get": { "summary": "Composer v2 repository root (metadata-url, available-packages)" } }),
        );
        paths.insert(
            "/api/composer/{owner}/{repository}/p2/{vendor}/{package}".into(),
            json!({ "get": { "summary": "Composer package versions with dist URL and shasum" } }),
        );
        paths.insert(
            "/api/composer/{owner}/{repository}/dists/{vendor}/{package}/{version}".into(),
            json!({ "get": { "summary": "Download a Composer dist zip" } }),
        );
        paths.insert(
            "/api/composer/{owner}/{repository}/{vendor}/{package}".into(),
            json!({ "put": { "summary": "Publish a Composer version (write token; base64 zip in `dist`)" } }),
        );
        paths.insert(
            "/api/crates/{owner}/{repository}/index/config.json".into(),
            json!({ "get": { "summary": "Cargo sparse registry config (dl, api, auth-required)" } }),
        );
        paths.insert(
            "/api/crates/{owner}/{repository}/index/{path}".into(),
            json!({ "get": { "summary": "Cargo sparse index file for one crate" } }),
        );
        paths.insert(
            "/api/crates/{owner}/{repository}/api/v1/crates/new".into(),
            json!({ "put": { "summary": "cargo publish (write token)" } }),
        );
        paths.insert(
            "/api/crates/{owner}/{repository}/crates/{crate}/{version}/download".into(),
            json!({ "get": { "summary": "Download a published .crate file" } }),
        );
        paths.insert(
            "/api/runner/jobs/{job}/artifacts/{name}".into(),
            json!({ "post": { "summary": "Runner agent: upload a build artifact for the job's run (?filename=)" } }),
        );
        paths.insert(
            "/api/repositories/{owner}/{repository}/actions/runs/{run}/artifacts".into(),
            json!({ "get": { "summary": "Artifacts of a workflow run" } }),
        );
        paths.insert(
            "/api/repositories/{owner}/{repository}/actions/runs/{run}/artifacts/{name}".into(),
            json!({
                "get": { "summary": "Download a workflow artifact" },
                "delete": { "summary": "Delete a workflow artifact (write access required)", "security": [{ "bearerAuth": [] }] }
            }),
        );
    }

    Json(document)
}
