use base64::Engine;
use laravel::http::{Response, StatusCode, header};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};

use crate::http::handlers::crates::credential_user;
use crate::models::{ComposerVersion, Owner, Repository};
use crate::packages as store;

/// Composer package names: `vendor/package`, both lowercase segments of letters, digits, `.`,
/// `-`, `_` starting with a letter or digit.
fn valid_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment.len() <= 100
        && segment
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && segment
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_'))
}

fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 64
        && version.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
}

fn registry_root() -> std::path::PathBuf {
    store::root().join("composer")
}

fn base_url(request: &Request, owner: &Owner, repository: &Repository) -> String {
    let scheme = request.header("x-forwarded-proto").unwrap_or("http");
    let host = request.header("host").unwrap_or("localhost");

    format!(
        "{scheme}://{host}/api/composer/{}/{}/",
        owner.username(),
        repository.name
    )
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

fn composer_error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

/// `GET /api/composer/{owner}/{repo}/packages.json`: the Composer v2 repository root metadata.
pub async fn root(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, owner_row)) = readable_repository(&request, &owner, &name).await? else {
        return Ok(composer_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let rows = ComposerVersion::query()
        .filter(ComposerVersion::repository_id.eq(repository.id))
        .order_by(ComposerVersion::id)
        .get()
        .await?;
    let mut packages: Vec<String> = rows.into_iter().map(|row| row.name).collect();
    packages.sort();
    packages.dedup();
    let base = base_url(&request, &owner_row, &repository);

    Ok(Json(json!({
        "packages": {},
        "metadata-url": format!("{base}p2/%package%"),
        "available-packages": packages,
    }))
    .into_response())
}

/// `GET /api/composer/{owner}/{repo}/p2/{vendor}/{package}`: every version of one package with
/// its dist download URL, type and sha1 shasum.
pub async fn metadata(
    Params((owner, name, vendor, package)): Params<(String, String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, owner_row)) = readable_repository(&request, &owner, &name).await? else {
        return Ok(composer_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let full = format!("{vendor}/{package}");
    let rows = ComposerVersion::query()
        .filter(ComposerVersion::repository_id.eq(repository.id) & ComposerVersion::name.eq(&full))
        .order_by(ComposerVersion::id)
        .get()
        .await?;
    if rows.is_empty() {
        return Ok(composer_error(StatusCode::NOT_FOUND, "Not found"));
    }
    let base = base_url(&request, &owner_row, &repository);
    let versions: Vec<Value> = rows
        .iter()
        .map(|row| {
            let mut metadata: Value = serde_json::from_str(&row.metadata).unwrap_or_else(|_| json!({}));
            if !metadata.is_object() {
                metadata = json!({});
            }
            metadata["name"] = json!(full);
            metadata["version"] = json!(row.version);
            metadata["dist"] = json!({
                "url": format!("{base}dists/{full}/{}", row.version),
                "type": "zip",
                "shasum": row.shasum,
            });
            metadata
        })
        .collect();

    Ok(Json(json!({ "packages": { full: versions } })).into_response())
}

/// `GET /api/composer/{owner}/{repo}/dists/{vendor}/{package}/{version}`: the stored dist zip.
pub async fn download(
    Params((owner, name, vendor, package, version)): Params<(String, String, String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = readable_repository(&request, &owner, &name).await? else {
        return Ok(composer_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let full = format!("{vendor}/{package}");
    let Some(row) = ComposerVersion::query()
        .filter(
            ComposerVersion::repository_id.eq(repository.id)
                & ComposerVersion::name.eq(&full)
                & ComposerVersion::version.eq(&version),
        )
        .first()
        .await?
    else {
        return Ok(composer_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let (root, repository_id, row_id, sha) = (registry_root(), repository.id, row.id, row.sha256.clone());
    let Some(bytes) = crate::git::blocking(move || Ok(store::read(&root, repository_id, row_id, &sha))).await? else {
        return Ok(composer_error(StatusCode::NOT_FOUND, "Not found"));
    };
    let mut response = bytes.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/zip"),
    );

    Ok(response)
}

/// `PUT /api/composer/{owner}/{repo}/{vendor}/{package}`: publish one version. JSON body with
/// `version`, the base64 dist zip in `dist`, optional `shasum` (sha1), and any Composer metadata
/// fields (`type`, `description`, `license`, `require`, ...).
pub async fn publish(
    Params((owner, name, vendor, package)): Params<(String, String, String, String)>,
    mut request: Request,
) -> laravel::Result<Response> {
    let Some(user) = credential_user(&request).await? else {
        return Ok(composer_error(
            StatusCode::UNAUTHORIZED,
            "A personal access token is required",
        ));
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(composer_error(StatusCode::NOT_FOUND, "Not found"));
    };
    if repository.is_archived() {
        return Ok(composer_error(StatusCode::FORBIDDEN, "The repository is archived."));
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(composer_error(
            StatusCode::FORBIDDEN,
            "Write access is required to publish.",
        ));
    }
    let full = format!("{vendor}/{package}");
    if !valid_segment(&vendor) || !valid_segment(&package) {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "Invalid package name"));
    }
    request.load_input().await?;
    let body = request.content().map(|content| content.to_vec()).unwrap_or_default();
    if body.len() > store::MAX_BYTES {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "The upload is too large."));
    }
    let Ok(mut document) = serde_json::from_slice::<Value>(&body) else {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "Malformed JSON body"));
    };
    let Some(version) = document
        .get("version")
        .and_then(|value| value.as_str())
        .map(str::to_owned)
    else {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "Missing version"));
    };
    if !valid_version(&version) {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "Invalid version"));
    }
    let Some(encoded) = document.get("dist").and_then(|value| value.as_str()) else {
        return Ok(composer_error(
            StatusCode::BAD_REQUEST,
            "Missing the base64 dist zip in `dist`",
        ));
    };
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(encoded) else {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "The dist is not valid base64"));
    };
    if bytes.is_empty() {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "The dist zip is empty"));
    }
    if bytes.len() > store::MAX_BYTES {
        return Ok(composer_error(StatusCode::BAD_REQUEST, "The upload is too large."));
    }
    let shasum: String = Sha1::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    if let Some(declared) = document.get("shasum").and_then(|value| value.as_str())
        && declared != shasum
    {
        return Ok(composer_error(
            StatusCode::BAD_REQUEST,
            "The declared shasum does not match the dist zip",
        ));
    }
    if ComposerVersion::query()
        .filter(
            ComposerVersion::repository_id.eq(repository.id)
                & ComposerVersion::name.eq(&full)
                & ComposerVersion::version.eq(&version),
        )
        .exists()
        .await?
    {
        return Ok(composer_error(
            StatusCode::BAD_REQUEST,
            &format!("cannot publish over existing version {version}"),
        ));
    }
    if let Some(object) = document.as_object_mut() {
        object.remove("dist");
        object.remove("shasum");
        object.remove("version");
    }
    let filename = format!("{package}-{version}.zip");
    let sha256 = store::digest(&bytes);
    let metadata = document.to_string();
    let row = create!(ComposerVersion {
        repository: &repository,
        name: full.as_str(),
        version: version.as_str(),
        filename: filename.as_str(),
        size_bytes: bytes.len() as u64,
        sha256: sha256.as_str(),
        shasum: shasum.as_str(),
        metadata: metadata.as_str(),
        created_by_id: Some(user.id),
    })
    .await?;
    let (root, repository_id, row_id) = (registry_root(), repository.id, row.id);
    crate::git::blocking(move || Ok(store::store(&root, repository_id, row_id, &bytes)?)).await?;

    Ok((StatusCode::CREATED, Json(json!({ "ok": true }))).into_response())
}
