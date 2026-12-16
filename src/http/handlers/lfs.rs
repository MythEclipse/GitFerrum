use laravel::http::{Response, StatusCode, header};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::git::{GitError, blocking, lfs as lfs_store, storage};
use crate::http::handlers::git::{authenticate, read_body, repository_name};
use crate::models::{LfsObject, Repository};

const LFS_JSON: &str = "application/vnd.git-lfs+json";

/// `POST /{owner}/{repo}.git/info/lfs/objects/batch`: tells git-lfs which objects it still has
/// to upload, or where to download the ones it asked for.
pub async fn batch(
    Params((owner, repository)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(name) = repository_name(&repository) else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let Some((row, _)) = Repository::lookup(&owner, name).await? else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let user = authenticate(&request).await?;
    let authorization = request.header("authorization").map(str::to_owned);
    let base = format!("{}/{owner}/{repository}/info/lfs/objects", request_base(&request));

    let body = read_body(request).await?;
    let Ok(payload) = serde_json::from_slice::<Value>(&body) else {
        return Ok(error(StatusCode::BAD_REQUEST, "The batch request must be JSON"));
    };
    let operation = payload["operation"].as_str().unwrap_or("download");
    let allowed = match operation {
        "upload" => match user.as_ref() {
            Some(user) => !row.archived_at.is_some() && row.can_write(Some(user)).await?,
            None => return Ok(unauthorized()),
        },
        "download" => row.can_read(user.as_ref()).await?,
        _ => return Ok(error(StatusCode::UNPROCESSABLE_ENTITY, "Unsupported operation")),
    };
    if !allowed {
        return Ok(access_denied(user.is_none()));
    }

    let root = storage::root();
    let quota = if operation == "upload" {
        crate::lfs::quota_bytes(row.id).await?
    } else {
        None
    };
    let mut projected = if quota.is_some() {
        crate::lfs::usage_bytes(row.id).await?
    } else {
        0
    };
    let mut objects = Vec::new();
    for object in payload["objects"].as_array().into_iter().flatten() {
        let oid = object["oid"].as_str().unwrap_or_default();
        let size = object["size"].as_i64().unwrap_or(-1);
        let mut entry = json!({ "oid": oid, "size": size });
        if !lfs_store::valid_oid(oid) {
            entry["error"] = json!({ "code": 422, "message": "Invalid object id" });
            objects.push(entry);
            continue;
        }
        let present = lfs_store::exists(&root, row.id, oid);
        if operation == "upload" {
            if !present {
                if !crate::lfs::fits(quota, projected, 0, size.max(0)) {
                    entry["error"] = json!({
                        "code": 422,
                        "message": format!(
                            "LFS storage quota exceeded: the repository stores {projected} of {} bytes",
                            quota.unwrap_or(0)
                        ),
                    });
                    objects.push(entry);
                    continue;
                }
                projected += size.max(0);
                entry["authenticated"] = json!(true);
                entry["actions"] = json!({
                    "upload": { "href": format!("{base}/{oid}"), "header": auth_headers(&authorization) },
                    "verify": { "href": format!("{base}/{oid}/verify"), "header": auth_headers(&authorization) },
                });
            }
        } else if present {
            entry["actions"] = json!({
                "download": { "href": format!("{base}/{oid}"), "header": auth_headers(&authorization) },
            });
        } else {
            entry["error"] = json!({ "code": 404, "message": "Object does not exist on the server" });
        }
        objects.push(entry);
    }

    Ok(json_response(
        StatusCode::OK,
        json!({ "transfer": "basic", "objects": objects }),
    ))
}

/// `PUT /{owner}/{repo}.git/info/lfs/objects/{oid}`: stores the uploaded bytes after checking
/// their sha256 equals `oid`.
pub async fn upload(
    Params((owner, repository, oid)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(name) = repository_name(&repository) else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let Some((row, _)) = Repository::lookup(&owner, name).await? else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthorized());
    };
    if row.archived_at.is_some() || !row.can_write(Some(&user)).await? {
        return Ok(access_denied(false));
    }

    let body = read_body(request).await?;
    if let Some(limit) = crate::lfs::quota_bytes(row.id).await? {
        let usage = crate::lfs::usage_bytes(row.id).await?;
        let replacing =
            match LfsObject::first_where(LfsObject::repository_id.eq(row.id) & LfsObject::oid.eq(&oid)).await? {
                Some(existing) => existing.size,
                None => 0,
            };
        if !crate::lfs::fits(Some(limit), usage, replacing, body.len() as i64) {
            return Ok(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                &format!("LFS storage quota exceeded: {usage} of {limit} bytes used"),
            ));
        }
    }
    let root = storage::root();
    let repository_id = row.id;
    let object_id = oid.clone();
    let stored = blocking(move || lfs_store::store(&root, repository_id, &object_id, &body)).await;
    let size = match stored {
        Ok(size) => size as i64,
        Err(GitError::Invalid(ref message)) => return Ok(error(StatusCode::UNPROCESSABLE_ENTITY, message)),
        Err(other) => return Err(other.into()),
    };
    crate::metrics::get().add_lfs_upload(size as u64);

    let existing = LfsObject::first_where(LfsObject::repository_id.eq(row.id) & LfsObject::oid.eq(&oid)).await?;
    match existing {
        Some(mut object) => update!(object { size: size }).await?,
        None => {
            create!(LfsObject {
                repository: &row,
                oid: &oid,
                size: size,
            })
            .await?;
        }
    }

    Ok(json_response(StatusCode::OK, json!({ "oid": oid, "size": size })))
}

/// `GET /{owner}/{repo}.git/info/lfs/objects/{oid}`: downloads stored object bytes.
pub async fn download(
    Params((owner, repository, oid)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(name) = repository_name(&repository) else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let Some((row, _)) = Repository::lookup(&owner, name).await? else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let user = authenticate(&request).await?;
    if !row.can_read(user.as_ref()).await? {
        return Ok(access_denied(user.is_none()));
    }

    let root = storage::root();
    let repository_id = row.id;
    let object_id = oid.clone();
    let object = blocking(move || lfs_store::read(&root, repository_id, &object_id)).await?;
    let Some(bytes) = object else {
        return Ok(error(StatusCode::NOT_FOUND, "Object does not exist on the server"));
    };

    let mut response = bytes.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/octet-stream"),
    );

    Ok(response)
}

/// `POST /{owner}/{repo}.git/info/lfs/objects/{oid}/verify`: confirms the stored object matches
/// the oid and size the client declared.
pub async fn verify(
    Params((owner, repository, oid)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(name) = repository_name(&repository) else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let Some((row, _)) = Repository::lookup(&owner, name).await? else {
        return Ok(error(StatusCode::NOT_FOUND, "Repository not found"));
    };
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthorized());
    };
    if row.archived_at.is_some() || !row.can_write(Some(&user)).await? {
        return Ok(access_denied(false));
    }
    let body = read_body(request).await?;
    let Ok(payload) = serde_json::from_slice::<Value>(&body) else {
        return Ok(error(StatusCode::BAD_REQUEST, "The verify request must be JSON"));
    };
    let declared_size = payload["size"].as_i64().unwrap_or(-1);

    let root = storage::root();
    let repository_id = row.id;
    let object_id = oid.clone();
    let object = blocking(move || lfs_store::read(&root, repository_id, &object_id)).await?;
    let Some(bytes) = object else {
        return Ok(error(StatusCode::NOT_FOUND, "Object does not exist on the server"));
    };
    let size = bytes.len() as i64;
    if lfs_store::oid_of(&bytes) != oid || size != declared_size {
        return Ok(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "The stored object does not match the declared oid and size",
        ));
    }

    Ok(json_response(StatusCode::OK, json!({ "oid": oid, "size": size })))
}

fn auth_headers(authorization: &Option<String>) -> Value {
    match authorization {
        Some(value) => json!({ "authorization": value }),
        None => json!({}),
    }
}

/// The scheme and host the client used, taken from the request itself.
fn request_base(request: &Request) -> String {
    let host = request.header("host").unwrap_or("localhost");
    let scheme = request
        .header("x-forwarded-proto")
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("http");

    format!("{scheme}://{host}")
}

fn json_response(status: StatusCode, value: Value) -> Response {
    let mut response = (status, value.to_string()).into_response();
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, header::HeaderValue::from_static(LFS_JSON));

    response
}

fn error(status: StatusCode, message: &str) -> Response {
    json_response(status, json!({ "message": message }))
}

/// `404` keeps private repositories from revealing that they exist; unauthenticated callers get
/// a `401` challenge so git-lfs can ask for credentials.
fn access_denied(unauthenticated: bool) -> Response {
    if unauthenticated {
        unauthorized()
    } else {
        error(StatusCode::NOT_FOUND, "Repository not found")
    }
}

fn unauthorized() -> Response {
    let mut response = error(StatusCode::UNAUTHORIZED, "Authentication required");
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static("Basic realm=\"GitFerrum\", charset=\"UTF-8\""),
    );

    response
}
