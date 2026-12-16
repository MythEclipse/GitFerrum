use base64::Engine;
use laravel::http::{Response, StatusCode, header};
use laravel::model::{create, update};
use laravel::prelude::*;
use rand::Rng;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::http::handlers::crates::credential_user;
use crate::models::{
    ContainerBlob, ContainerManifest, ContainerTag, ContainerUpload, Owner, PersonalAccessToken, Repository, User,
};
use crate::packages as store;

fn registry_root() -> std::path::PathBuf {
    store::root().join("registry")
}

fn upload_root() -> std::path::PathBuf {
    store::root().join("registry-uploads")
}

fn valid_digest(digest: &str) -> bool {
    digest
        .strip_prefix("sha256:")
        .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn valid_reference(reference: &str) -> bool {
    !reference.is_empty()
        && reference.len() <= 128
        && reference.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && reference
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn percent_decode(value: &str) -> String {
    let mut out = String::new();
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                if let Ok(byte) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                    out.push(byte as char);
                    index += 3;
                    continue;
                }
                out.push('%');
                index += 1;
            }
            b'+' => {
                out.push(' ');
                index += 1;
            }
            byte => {
                out.push(byte as char);
                index += 1;
            }
        }
    }
    out
}

fn query_parameter(request: &Request, key: &str) -> Option<String> {
    let query = request.uri().query()?;
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        if name == key {
            return Some(percent_decode(value));
        }
    }
    None
}

async fn docker_user(request: &Request) -> laravel::Result<Option<User>> {
    if let Some(encoded) = request
        .header("authorization")
        .and_then(|value| value.strip_prefix("Basic ").or_else(|| value.strip_prefix("basic ")))
    {
        let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(encoded.trim()) else {
            return Ok(None);
        };
        let Ok(text) = String::from_utf8(decoded) else {
            return Ok(None);
        };
        let Some((_username, password)) = text.split_once(':') else {
            return Ok(None);
        };
        let Some(token) = PersonalAccessToken::find_valid(password.trim()).await? else {
            return Ok(None);
        };
        return User::first_where(User::id.eq(token.user_id)).await;
    }
    credential_user(request).await
}

async fn readable(request: &Request, owner: &str, name: &str) -> laravel::Result<Option<(Repository, Owner)>> {
    let Some((repository, owner_row)) = Repository::lookup(owner, name).await? else {
        return Ok(None);
    };
    let user = docker_user(request).await?;
    if !repository.can_read(user.as_ref()).await? {
        return Ok(None);
    }

    Ok(Some((repository, owner_row)))
}

fn docker_error(status: StatusCode, code: &str, message: &str) -> Response {
    let mut response = (
        status,
        Json(json!({ "errors": [{ "code": code, "message": message }] })),
    )
        .into_response();
    if status == StatusCode::UNAUTHORIZED {
        response.headers_mut().insert(
            header::WWW_AUTHENTICATE,
            header::HeaderValue::from_static("Basic realm=\"GitFerrum\""),
        );
    }

    response
}

/// `GET /v2/`: the Docker Registry API version check.
pub async fn version() -> Response {
    let mut response = Json(json!({})).into_response();
    response.headers_mut().insert(
        "Docker-Distribution-API-Version",
        header::HeaderValue::from_static("registry/2.0"),
    );

    response
}

/// `GET /v2/{owner}/{repo}/blobs/{digest}`: the stored blob bytes.
pub async fn blob(
    Params((owner, name, digest)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = readable(&request, &owner, &name).await? else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "NAME_UNKNOWN",
            "repository not found",
        ));
    };
    if !valid_digest(&digest) {
        return Ok(docker_error(
            StatusCode::BAD_REQUEST,
            "DIGEST_INVALID",
            "invalid digest",
        ));
    }
    let Some(row) = ContainerBlob::query()
        .filter(ContainerBlob::repository_id.eq(repository.id) & ContainerBlob::digest.eq(&digest))
        .first()
        .await?
    else {
        return Ok(docker_error(StatusCode::NOT_FOUND, "BLOB_UNKNOWN", "blob unknown"));
    };
    let hex = digest.trim_start_matches("sha256:").to_owned();
    let (root, repository_id, row_id) = (registry_root(), repository.id, row.id);
    let Some(bytes) = crate::git::blocking(move || Ok(store::read(&root, repository_id, row_id, &hex))).await? else {
        return Ok(docker_error(StatusCode::NOT_FOUND, "BLOB_UNKNOWN", "blob unknown"));
    };
    let mut response = bytes.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(value) = header::HeaderValue::from_str(&digest) {
        response.headers_mut().insert("Docker-Content-Digest", value);
    }

    Ok(response)
}

fn apply_headers(mut response: Response, headers: Vec<(&'static str, String)>) -> Response {
    for (name, value) in headers {
        if let Ok(value) = header::HeaderValue::from_str(&value) {
            response.headers_mut().insert(name, value);
        }
    }

    response
}

/// `POST /v2/{owner}/{repo}/blobs/uploads/`: starts a blob upload session.
pub async fn start_upload(
    Params((owner, name)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(user) = docker_user(&request).await? else {
        return Ok(docker_error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "authentication required",
        ));
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "NAME_UNKNOWN",
            "repository not found",
        ));
    };
    if repository.is_archived() {
        return Ok(docker_error(
            StatusCode::FORBIDDEN,
            "DENIED",
            "the repository is archived",
        ));
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(docker_error(
            StatusCode::FORBIDDEN,
            "DENIED",
            "write access is required",
        ));
    }
    let mut bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut bytes);
    let token: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    create!(ContainerUpload {
        repository: &repository,
        token: token.as_str(),
        created_by_id: Some(user.id),
    })
    .await?;
    let (root, token_copy) = (upload_root(), token.clone());
    crate::git::blocking(move || {
        std::fs::create_dir_all(&root)?;
        std::fs::write(root.join(&token_copy), b"")?;

        Ok(())
    })
    .await?;
    let location = format!("/v2/{owner}/{name}/blobs/uploads/{token}");

    Ok(apply_headers(
        StatusCode::ACCEPTED.into_response(),
        vec![
            ("Location", location),
            ("Docker-Upload-UUID", token),
            ("Range", "0-0".to_owned()),
        ],
    ))
}

async fn upload_for(repository: &Repository, token: &str) -> laravel::Result<Option<ContainerUpload>> {
    ContainerUpload::first_where(ContainerUpload::repository_id.eq(repository.id) & ContainerUpload::token.eq(token))
        .await
}

async fn writable_user_and_repository(
    request: &Request,
    owner: &str,
    name: &str,
) -> laravel::Result<Result<(User, Repository), Response>> {
    let Some(user) = docker_user(request).await? else {
        return Ok(Err(docker_error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "authentication required",
        )));
    };
    let Some((repository, _owner)) = Repository::lookup(owner, name).await? else {
        return Ok(Err(docker_error(
            StatusCode::NOT_FOUND,
            "NAME_UNKNOWN",
            "repository not found",
        )));
    };
    if repository.is_archived() {
        return Ok(Err(docker_error(
            StatusCode::FORBIDDEN,
            "DENIED",
            "the repository is archived",
        )));
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(Err(docker_error(
            StatusCode::FORBIDDEN,
            "DENIED",
            "write access is required",
        )));
    }

    Ok(Ok((user, repository)))
}

/// `PATCH /v2/{owner}/{repo}/blobs/uploads/{token}`: appends bytes to an upload session.
pub async fn patch_upload(
    Params((owner, name, token)): Params<(String, String, String)>,
    mut request: Request,
) -> laravel::Result<Response> {
    let (user, repository) = match writable_user_and_repository(&request, &owner, &name).await? {
        Ok(value) => value,
        Err(response) => return Ok(response),
    };
    let _ = user;
    let Some(_upload) = upload_for(&repository, &token).await? else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "BLOB_UPLOAD_UNKNOWN",
            "upload not found",
        ));
    };
    request.load_input().await?;
    let data = request.content().map(|content| content.to_vec()).unwrap_or_default();
    let path = upload_root().join(&token);
    let length = crate::git::blocking(move || {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new().append(true).open(path)?;
        file.write_all(&data)?;
        Ok(file.metadata()?.len())
    })
    .await?;
    let location = format!("/v2/{owner}/{name}/blobs/uploads/{token}");

    Ok(apply_headers(
        StatusCode::ACCEPTED.into_response(),
        vec![
            ("Location", location),
            ("Docker-Upload-UUID", token),
            ("Range", format!("0-{}", length.saturating_sub(1))),
        ],
    ))
}

/// `PUT /v2/{owner}/{repo}/blobs/uploads/{token}?digest=sha256:...`: finishes the upload,
/// verifies the digest and stores the blob.
pub async fn finish_upload(
    Params((owner, name, token)): Params<(String, String, String)>,
    mut request: Request,
) -> laravel::Result<Response> {
    let (user, repository) = match writable_user_and_repository(&request, &owner, &name).await? {
        Ok(value) => value,
        Err(response) => return Ok(response),
    };
    let Some(upload) = upload_for(&repository, &token).await? else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "BLOB_UPLOAD_UNKNOWN",
            "upload not found",
        ));
    };
    let Some(digest) = query_parameter(&request, "digest") else {
        return Ok(docker_error(
            StatusCode::BAD_REQUEST,
            "DIGEST_INVALID",
            "missing digest",
        ));
    };
    if !valid_digest(&digest) {
        return Ok(docker_error(
            StatusCode::BAD_REQUEST,
            "DIGEST_INVALID",
            "invalid digest",
        ));
    }
    request.load_input().await?;
    let tail = request.content().map(|content| content.to_vec()).unwrap_or_default();
    let path = upload_root().join(&token);
    let computed = crate::git::blocking(move || {
        use std::io::Write;
        if !tail.is_empty() {
            let mut file = std::fs::OpenOptions::new().append(true).open(&path)?;
            file.write_all(&tail)?;
        }
        let bytes = std::fs::read(&path)?;
        let computed: String = Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();

        Ok((computed, bytes))
    })
    .await?;
    if computed.0 != digest.trim_start_matches("sha256:") {
        return Ok(docker_error(
            StatusCode::BAD_REQUEST,
            "DIGEST_INVALID",
            "the uploaded bytes do not match the digest",
        ));
    }
    let existing = ContainerBlob::query()
        .filter(ContainerBlob::repository_id.eq(repository.id) & ContainerBlob::digest.eq(&digest))
        .first()
        .await?;
    let is_new = existing.is_none();
    let row = match existing {
        Some(row) => row,
        None => {
            create!(ContainerBlob {
                repository: &repository,
                digest: digest.as_str(),
                size_bytes: computed.1.len() as u64,
                created_by_id: Some(user.id),
            })
            .await?
        }
    };
    if is_new {
        let (root, repository_id, row_id, bytes) = (registry_root(), repository.id, row.id, computed.1.clone());
        crate::git::blocking(move || Ok(store::store(&root, repository_id, row_id, &bytes)?)).await?;
    }
    let path = upload_root().join(&token);
    crate::git::blocking(move || {
        let _ = std::fs::remove_file(path);

        Ok(())
    })
    .await?;
    upload.delete().await?;
    let location = format!("/v2/{owner}/{name}/blobs/{digest}");

    Ok(apply_headers(
        StatusCode::CREATED.into_response(),
        vec![("Location", location), ("Docker-Content-Digest", digest)],
    ))
}

/// `GET /v2/{owner}/{repo}/manifests/{reference}`: a manifest by tag or digest.
pub async fn manifest(
    Params((owner, name, reference)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = readable(&request, &owner, &name).await? else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "NAME_UNKNOWN",
            "repository not found",
        ));
    };
    let digest = if valid_digest(&reference) {
        reference.clone()
    } else {
        match ContainerTag::query()
            .filter(ContainerTag::repository_id.eq(repository.id) & ContainerTag::name.eq(&reference))
            .first()
            .await?
        {
            Some(tag) => tag.digest,
            None => {
                return Ok(docker_error(
                    StatusCode::NOT_FOUND,
                    "MANIFEST_UNKNOWN",
                    "manifest unknown",
                ));
            }
        }
    };
    let Some(row) = ContainerManifest::query()
        .filter(ContainerManifest::repository_id.eq(repository.id) & ContainerManifest::digest.eq(&digest))
        .first()
        .await?
    else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "MANIFEST_UNKNOWN",
            "manifest unknown",
        ));
    };
    let hex = digest.trim_start_matches("sha256:").to_owned();
    let (root, repository_id, row_id) = (registry_root(), repository.id, row.id);
    let Some(bytes) = crate::git::blocking(move || Ok(store::read(&root, repository_id, row_id, &hex))).await? else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "MANIFEST_UNKNOWN",
            "manifest unknown",
        ));
    };
    let mut response = bytes.into_response();
    if let Ok(value) = header::HeaderValue::from_str(&row.media_type) {
        response.headers_mut().insert(header::CONTENT_TYPE, value);
    }
    if let Ok(value) = header::HeaderValue::from_str(&digest) {
        response.headers_mut().insert("Docker-Content-Digest", value);
    }

    Ok(response)
}

/// `PUT /v2/{owner}/{repo}/manifests/{reference}`: stores a manifest and, unless the reference
/// is a digest, points the tag at it.
pub async fn put_manifest(
    Params((owner, name, reference)): Params<(String, String, String)>,
    mut request: Request,
) -> laravel::Result<Response> {
    let (user, repository) = match writable_user_and_repository(&request, &owner, &name).await? {
        Ok(value) => value,
        Err(response) => return Ok(response),
    };
    let is_digest = valid_digest(&reference);
    if !is_digest && !valid_reference(&reference) {
        return Ok(docker_error(StatusCode::BAD_REQUEST, "TAG_INVALID", "invalid tag"));
    }
    request.load_input().await?;
    let bytes = request.content().map(|content| content.to_vec()).unwrap_or_default();
    if bytes.is_empty() || serde_json::from_slice::<Value>(&bytes).is_err() {
        return Ok(docker_error(
            StatusCode::BAD_REQUEST,
            "MANIFEST_INVALID",
            "the manifest is not JSON",
        ));
    }
    let hex: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let digest = format!("sha256:{hex}");
    if is_digest && reference != digest {
        return Ok(docker_error(
            StatusCode::BAD_REQUEST,
            "DIGEST_INVALID",
            "the manifest does not match the digest",
        ));
    }
    let media_type = request
        .header("content-type")
        .unwrap_or("application/vnd.oci.image.manifest.v1+json")
        .split(';')
        .next()
        .unwrap_or("application/vnd.oci.image.manifest.v1+json")
        .trim()
        .to_owned();
    let is_new = match ContainerManifest::query()
        .filter(ContainerManifest::repository_id.eq(repository.id) & ContainerManifest::digest.eq(&digest))
        .first()
        .await?
    {
        Some(row) => {
            let _ = row;
            false
        }
        None => true,
    };
    if is_new {
        let row = create!(ContainerManifest {
            repository: &repository,
            digest: digest.as_str(),
            media_type: media_type.as_str(),
            size_bytes: bytes.len() as u64,
            created_by_id: Some(user.id),
        })
        .await?;
        let (root, repository_id, row_id) = (registry_root(), repository.id, row.id);
        crate::git::blocking(move || Ok(store::store(&root, repository_id, row_id, &bytes)?)).await?;
    }
    if !is_digest {
        match ContainerTag::query()
            .filter(ContainerTag::repository_id.eq(repository.id) & ContainerTag::name.eq(&reference))
            .first()
            .await?
        {
            Some(mut tag) => {
                update!(tag {
                    digest: digest.as_str()
                })
                .await?
            }
            None => {
                create!(ContainerTag {
                    repository: &repository,
                    name: reference.as_str(),
                    digest: digest.as_str(),
                })
                .await?;
            }
        }
    }
    let location = format!("/v2/{owner}/{name}/manifests/{digest}");

    Ok(apply_headers(
        StatusCode::CREATED.into_response(),
        vec![("Location", location), ("Docker-Content-Digest", digest)],
    ))
}

/// `GET /v2/{owner}/{repo}/tags/list`: the repository's tags.
pub async fn tags(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, _owner)) = readable(&request, &owner, &name).await? else {
        return Ok(docker_error(
            StatusCode::NOT_FOUND,
            "NAME_UNKNOWN",
            "repository not found",
        ));
    };
    let mut tags: Vec<String> = ContainerTag::query()
        .filter(ContainerTag::repository_id.eq(repository.id))
        .order_by(ContainerTag::name)
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    tags.sort();

    Ok(Json(json!({ "name": format!("{owner}/{name}"), "tags": tags })).into_response())
}
