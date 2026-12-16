use base64::Engine;
use laravel::http::{Response, StatusCode, header};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};
use sha1::Sha1;
use sha2::{Digest, Sha512};

use crate::http::handlers::crates::credential_user;
use crate::models::{NpmVersion, Owner, Repository};
use crate::packages as store;

/// npm package names: lowercase letters, digits, `.`, `-` and `_`, not starting with `.` or `_`.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && !name.starts_with('.')
        && !name.starts_with('_')
        && name.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || matches!(character, '.' | '-' | '_')
        })
}

fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 64
        && version
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '+'))
}

fn registry_root() -> std::path::PathBuf {
    store::root().join("npm")
}

fn base_url(request: &Request, owner: &Owner, repository: &Repository) -> String {
    let scheme = request.header("x-forwarded-proto").unwrap_or("http").to_owned();
    let host = request.header("host").unwrap_or("localhost").to_owned();

    format!("{scheme}://{host}/api/npm/{}/{}/", owner.username(), repository.name)
}

async fn readable_repository(
    request: &Request,
    owner: &str,
    name: &str,
) -> laravel::Result<Option<(Repository, Owner)>> {
    let Some((repository, owner_row)) = Repository::lookup(owner, name).await? else {
        return Ok(None);
    };
    let user = credential_user(request).await?;
    if !repository.can_read(user.as_ref()).await? {
        return Ok(None);
    }

    Ok(Some((repository, owner_row)))
}

fn npm_error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

/// `GET /api/npm/{owner}/{repo}/{package}`: the npm packument of one package (all published
/// versions with their dist tarball URL, shasum and integrity).
pub async fn packument(
    Params((owner, name, package)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, owner_row)) = readable_repository(&request, &owner, &name).await? else {
        return Ok(npm_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let package = package.to_lowercase();
    let rows = NpmVersion::query()
        .filter(NpmVersion::repository_id.eq(repository.id) & NpmVersion::name.eq(&package))
        .order_by(NpmVersion::id)
        .get()
        .await?;
    if rows.is_empty() {
        return Ok(npm_error(StatusCode::NOT_FOUND, "Not found"));
    }
    let base = base_url(&request, &owner_row, &repository);
    let mut versions = serde_json::Map::new();
    let mut latest = String::new();
    for row in &rows {
        let mut metadata: Value = serde_json::from_str(&row.metadata).unwrap_or_else(|_| json!({}));
        metadata["dist"] = json!({
            "tarball": format!("{base}{package}/-/{filename}", filename = row.filename),
            "shasum": row.shasum,
            "integrity": row.integrity,
        });
        versions.insert(row.version.clone(), metadata);
        latest = row.version.clone();
    }

    Ok(Json(json!({
        "_id": package,
        "name": package,
        "dist-tags": { "latest": latest },
        "versions": versions,
    }))
    .into_response())
}

/// `GET /api/npm/{owner}/{repo}/{package}/-/{filename}`: the stored tarball bytes.
pub async fn download(
    Params((owner, name, package, filename)): Params<(String, String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = readable_repository(&request, &owner, &name).await? else {
        return Ok(npm_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let package = package.to_lowercase();
    let Some(row) = NpmVersion::query()
        .filter(
            NpmVersion::repository_id.eq(repository.id)
                & NpmVersion::name.eq(&package)
                & NpmVersion::filename.eq(&filename),
        )
        .first()
        .await?
    else {
        return Ok(npm_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let (root, repository_id, row_id, sha) = (registry_root(), repository.id, row.id, row.sha256.clone());
    let Some(bytes) = crate::git::blocking(move || Ok(store::read(&root, repository_id, row_id, &sha))).await? else {
        return Ok(npm_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let mut response = bytes.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/octet-stream"),
    );

    Ok(response)
}

/// `PUT /api/npm/{owner}/{repo}/{package}`: `npm publish`. The body is the publish document:
/// `versions` holds the metadata per version and `_attachments` holds the base64 tarball bytes.
pub async fn publish(
    Params((owner, name, package)): Params<(String, String, String)>,
    mut request: Request,
) -> laravel::Result<Response> {
    let Some(user) = credential_user(&request).await? else {
        return Ok(npm_error(
            StatusCode::UNAUTHORIZED,
            "A personal access token is required",
        ));
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(npm_error(StatusCode::NOT_FOUND, "Not found"));
    };
    if repository.is_archived() {
        return Ok(npm_error(StatusCode::FORBIDDEN, "The repository is archived."));
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(npm_error(StatusCode::FORBIDDEN, "Write access is required to publish."));
    }
    let package = package.to_lowercase();
    if !valid_name(&package) {
        return Ok(npm_error(StatusCode::BAD_REQUEST, "Invalid package name"));
    }
    request.load_input().await?;
    let body = request.content().map(|content| content.to_vec()).unwrap_or_default();
    if body.len() > store::MAX_BYTES {
        return Ok(npm_error(StatusCode::BAD_REQUEST, "The upload is too large."));
    }
    let Ok(document) = serde_json::from_slice::<Value>(&body) else {
        return Ok(npm_error(StatusCode::BAD_REQUEST, "Malformed JSON body"));
    };
    let Some(versions) = document.get("versions").and_then(|value| value.as_object()) else {
        return Ok(npm_error(StatusCode::BAD_REQUEST, "Missing versions"));
    };
    let Some(attachments) = document.get("_attachments").and_then(|value| value.as_object()) else {
        return Ok(npm_error(StatusCode::BAD_REQUEST, "Missing attachments"));
    };
    if versions.is_empty() || versions.len() > 10 {
        return Ok(npm_error(StatusCode::BAD_REQUEST, "Publish one version at a time"));
    }
    for (version, metadata) in versions {
        if !valid_version(version) {
            return Ok(npm_error(StatusCode::BAD_REQUEST, "Invalid version"));
        }
        let mut tarball: Option<(String, Vec<u8>)> = None;
        for (key, attachment) in attachments {
            let Some(file) = key.split('/').next_back() else {
                continue;
            };
            if !file.ends_with(".tgz") {
                continue;
            }
            if file != format!("{package}-{version}.tgz") {
                continue;
            }
            let Some(encoded) = attachment.get("data").and_then(|data| data.as_str()) else {
                continue;
            };
            let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(encoded) else {
                return Ok(npm_error(
                    StatusCode::BAD_REQUEST,
                    "Attachment data is not valid base64",
                ));
            };
            tarball = Some((file.to_owned(), bytes));
            break;
        }
        let Some((filename, bytes)) = tarball else {
            return Ok(npm_error(StatusCode::BAD_REQUEST, "The attachment tarball is missing"));
        };
        if bytes.is_empty() {
            return Ok(npm_error(StatusCode::BAD_REQUEST, "The tarball is empty"));
        }
        let shasum: String = Sha1::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        if let Some(declared) = metadata
            .get("dist")
            .and_then(|dist| dist.get("shasum"))
            .and_then(|value| value.as_str())
            && declared != shasum
        {
            return Ok(npm_error(
                StatusCode::BAD_REQUEST,
                "The declared shasum does not match the tarball",
            ));
        }
        if NpmVersion::query()
            .filter(
                NpmVersion::repository_id.eq(repository.id)
                    & NpmVersion::name.eq(&package)
                    & NpmVersion::version.eq(version.as_str()),
            )
            .exists()
            .await?
        {
            return Ok(npm_error(
                StatusCode::BAD_REQUEST,
                &format!("cannot publish over existing version {version}"),
            ));
        }
        let integrity = format!(
            "sha512-{}",
            base64::engine::general_purpose::STANDARD.encode(Sha512::digest(&bytes))
        );
        let sha256 = store::digest(&bytes);
        let row = create!(NpmVersion {
            repository: &repository,
            name: package.as_str(),
            version: version.as_str(),
            filename: filename.as_str(),
            size_bytes: bytes.len() as u64,
            sha256: sha256.as_str(),
            shasum: shasum.as_str(),
            integrity: integrity.as_str(),
            metadata: metadata.to_string().as_str(),
            created_by_id: Some(user.id),
        })
        .await?;
        let (root, repository_id, row_id, data) = (registry_root(), repository.id, row.id, bytes.clone());
        crate::git::blocking(move || Ok(store::store(&root, repository_id, row_id, &data)?)).await?;
    }

    Ok((StatusCode::CREATED, Json(json!({ "ok": true }))).into_response())
}
