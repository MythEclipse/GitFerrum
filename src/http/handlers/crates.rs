use laravel::http::{Response, StatusCode, header};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{CrateVersion, Owner, PersonalAccessToken, Repository, User};
use crate::packages as store;

/// Crate names: lowercase letters, digits, `-` and `_`, 1 to 64 characters.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || matches!(character, '-' | '_')
        })
}

/// Versions: letters, digits, `.`, `-` and `+`, 1 to 64 characters.
fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 64
        && version
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '+'))
}

/// The sparse index path cargo expects for a crate name (`1/…`, `2/…`, `3/a/…`, `ab/cd/…`).
fn index_directory(name: &str) -> String {
    match name.len() {
        1 => "1".to_owned(),
        2 => "2".to_owned(),
        3 => format!("3/{}", &name[..1]),
        _ => format!("{}/{}", &name[..2], &name[2..4]),
    }
}

fn cargo_error(status: StatusCode, detail: &str) -> Response {
    (status, Json(json!({ "errors": [{ "detail": detail }] }))).into_response()
}

/// Resolves the signed-in user from `Authorization`, accepting both `Bearer <token>` and the raw
/// token cargo sends with `cargo publish` / private registries.
pub(crate) async fn credential_user(request: &Request) -> laravel::Result<Option<User>> {
    let Some(value) = request.header("authorization") else {
        return Ok(None);
    };
    let token = value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
        .unwrap_or(value)
        .trim();
    let Some(token_row) = PersonalAccessToken::find_valid(token).await? else {
        return Ok(None);
    };

    User::first_where(User::id.eq(token_row.user_id)).await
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

fn base_url(request: &Request, owner: &Owner, repository: &Repository) -> String {
    let scheme = request.header("x-forwarded-proto").unwrap_or("http").to_owned();
    let host = request.header("host").unwrap_or("localhost").to_owned();

    format!("{scheme}://{host}/api/crates/{}/{}/", owner.username(), repository.name)
}

/// `GET /api/crates/{owner}/{repo}/index/config.json`: the sparse index configuration cargo
/// reads first. Private repositories require authentication for index and downloads.
pub async fn config(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, owner_row)) = Repository::lookup(&owner, &name).await? else {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such registry."));
    };
    let base = base_url(&request, &owner_row, &repository);
    let private = !repository.can_read(None).await?;

    Ok(Json(json!({
        "dl": format!("{base}crates"),
        "api": base,
        "auth-required": private,
    }))
    .into_response())
}

fn index_line(row: &CrateVersion) -> serde_json::Value {
    let metadata: serde_json::Value = serde_json::from_str(&row.metadata).unwrap_or_else(|_| json!({}));
    let mut line = json!({
        "name": row.name,
        "vers": row.version,
        "deps": metadata.get("deps").cloned().unwrap_or_else(|| json!([])),
        "cksum": row.checksum,
        "features": metadata.get("features").cloned().unwrap_or_else(|| json!({})),
        "yanked": false,
        "links": metadata.get("links").cloned().unwrap_or(serde_json::Value::Null),
        "v": 2,
    });
    if let Some(features2) = metadata.get("features2")
        && features2.as_object().is_some_and(|object| !object.is_empty())
    {
        line["features2"] = features2.clone();
    }
    if let Some(rust_version) = metadata.get("rust_version").and_then(|version| version.as_str()) {
        line["rust_version"] = json!(rust_version);
    }

    line
}

/// `GET /api/crates/{owner}/{repo}/index/{path}`: the sparse index file of one crate (one JSON
/// line per published version, in publish order).
pub async fn index(
    Params((owner, name, path)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = readable_repository(&request, &owner, &name).await? else {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such registry."));
    };
    let Some(crate_name) = path.rsplit('/').next().map(str::to_lowercase) else {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such crate."));
    };
    if !valid_name(&crate_name) {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such crate."));
    }
    let wanted_path = format!("{}/{}", index_directory(&crate_name), crate_name);
    if path.to_lowercase() != wanted_path {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such crate."));
    }
    let rows = CrateVersion::query()
        .filter(CrateVersion::repository_id.eq(repository.id) & CrateVersion::name.eq(&crate_name))
        .order_by(CrateVersion::id)
        .get()
        .await?;
    if rows.is_empty() {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such crate."));
    }
    let mut body = String::new();
    for row in &rows {
        body.push_str(&index_line(row).to_string());
        body.push('\n');
    }
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("text/plain; charset=utf-8"),
    );

    Ok(response)
}

/// Splits cargo's publish body: a little-endian u32 metadata length, the JSON metadata, a
/// little-endian u32 crate length and the `.crate` bytes.
fn parse_publish_body(body: &[u8]) -> Option<(serde_json::Value, &[u8])> {
    if body.len() < 8 {
        return None;
    }
    let metadata_len = u32::from_le_bytes(body[0..4].try_into().ok()?) as usize;
    let metadata_end = 4usize.checked_add(metadata_len)?;
    if body.len() < metadata_end + 4 {
        return None;
    }
    let metadata: serde_json::Value = serde_json::from_slice(&body[4..metadata_end]).ok()?;
    let crate_len = u32::from_le_bytes(body[metadata_end..metadata_end + 4].try_into().ok()?) as usize;
    let crate_start = metadata_end + 4;
    let crate_end = crate_start.checked_add(crate_len)?;
    if body.len() < crate_end {
        return None;
    }

    Some((metadata, &body[crate_start..crate_end]))
}

/// `PUT /api/crates/{owner}/{repo}/api/v1/crates/new`: `cargo publish`. Needs a token with write
/// access (sent as `Authorization: <token>` or `Bearer <token>`).
pub async fn publish(
    Params((owner, name)): Params<(String, String)>,
    mut request: Request,
) -> laravel::Result<Response> {
    let Some(user) = credential_user(&request).await? else {
        return Ok(cargo_error(
            StatusCode::UNAUTHORIZED,
            "A personal access token is required to publish.",
        ));
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such registry."));
    };
    if repository.is_archived() {
        return Ok(cargo_error(StatusCode::FORBIDDEN, "The repository is archived."));
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(cargo_error(
            StatusCode::FORBIDDEN,
            "Write access is required to publish.",
        ));
    }
    request.load_input().await?;
    let body = request.content().map(|content| content.to_vec()).unwrap_or_default();
    if body.len() > store::MAX_BYTES {
        return Ok(cargo_error(StatusCode::BAD_REQUEST, "The upload is too large."));
    }
    let Some((metadata, crate_bytes)) = parse_publish_body(&body) else {
        return Ok(cargo_error(StatusCode::BAD_REQUEST, "Malformed publish body."));
    };
    let crate_name = metadata
        .get("name")
        .and_then(|value| value.as_str())
        .map(str::to_lowercase)
        .unwrap_or_default();
    if !valid_name(&crate_name) {
        return Ok(cargo_error(StatusCode::BAD_REQUEST, "Invalid crate name."));
    }
    let version = metadata
        .get("vers")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_owned();
    if !valid_version(&version) {
        return Ok(cargo_error(StatusCode::BAD_REQUEST, "Invalid crate version."));
    }
    if crate_bytes.is_empty() {
        return Ok(cargo_error(StatusCode::BAD_REQUEST, "The crate file is empty."));
    }
    let checksum = store::digest(crate_bytes);
    if CrateVersion::query()
        .filter(
            CrateVersion::repository_id.eq(repository.id)
                & CrateVersion::name.eq(&crate_name)
                & CrateVersion::version.eq(&version),
        )
        .exists()
        .await?
    {
        return Ok(cargo_error(
            StatusCode::BAD_REQUEST,
            &format!("crate version `{crate_name}@{version}` already exists"),
        ));
    }
    let row = create!(CrateVersion {
        repository: &repository,
        name: crate_name.as_str(),
        version: version.as_str(),
        checksum: checksum.as_str(),
        metadata: metadata.to_string().as_str(),
        size_bytes: crate_bytes.len() as u64,
        created_by_id: Some(user.id),
    })
    .await?;
    let (root, repository_id, row_id, data) = (
        store::root().join("registry"),
        repository.id,
        row.id,
        crate_bytes.to_vec(),
    );
    let stored = crate::git::blocking(move || Ok(store::store(&root, repository_id, row_id, &data)?)).await?;
    if stored != checksum {
        row.delete().await?;
        return Ok(cargo_error(StatusCode::INTERNAL_SERVER_ERROR, "Can't store the crate."));
    }

    Ok(Json(json!({
        "warnings": {
            "invalid_categories": [],
            "invalid_badges": [],
            "other": [],
        }
    }))
    .into_response())
}

/// `GET /api/crates/{owner}/{repo}/crates/{crate}/{version}/download`: the `.crate` bytes.
pub async fn download(
    Params((owner, name, crate_name, version)): Params<(String, String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = readable_repository(&request, &owner, &name).await? else {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such crate."));
    };
    let crate_name = crate_name.to_lowercase();
    let Some(row) = CrateVersion::query()
        .filter(
            CrateVersion::repository_id.eq(repository.id)
                & CrateVersion::name.eq(&crate_name)
                & CrateVersion::version.eq(&version),
        )
        .first()
        .await?
    else {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "No such crate version."));
    };
    let (root, repository_id, row_id, checksum) = (
        store::root().join("registry"),
        repository.id,
        row.id,
        row.checksum.clone(),
    );
    let Some(bytes) = crate::git::blocking(move || Ok(store::read(&root, repository_id, row_id, &checksum))).await?
    else {
        return Ok(cargo_error(StatusCode::NOT_FOUND, "The crate file is missing."));
    };
    let mut response = bytes.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/octet-stream"),
    );

    Ok(response)
}
