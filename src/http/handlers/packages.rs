use laravel::auth::Auth;
use laravel::http::{Response, header};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::json;

use crate::git::blocking;
use crate::http::handlers::access::Access;
use crate::http::handlers::api::{authenticate, forbidden, not_found, unauthenticated, visible_repository};
use crate::http::handlers::profiles::Profile;
use crate::models::{Package, PackageVersion, Repository, User};
use crate::packages as store;

#[laravel::query]
pub struct UploadQuery {
    pub filename: Option<String>,
}

#[derive(Serialize)]
pub struct VersionPayload {
    pub version: String,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub uploaded_at: Timestamp,
}

#[derive(Serialize)]
pub struct PackagePayload {
    pub name: String,
    pub versions: Vec<VersionPayload>,
}

async fn list_packages(repository_id: &u64) -> laravel::Result<Vec<PackagePayload>> {
    let mut packages = Vec::new();
    for package in Package::query()
        .filter(Package::repository_id.eq(repository_id))
        .order_by(Package::name)
        .get()
        .await?
    {
        let versions = PackageVersion::query()
            .filter(PackageVersion::package_id.eq(package.id))
            .order_by(PackageVersion::id)
            .get()
            .await?
            .into_iter()
            .map(|version| VersionPayload {
                version: version.version,
                filename: version.filename,
                size_bytes: version.size_bytes,
                sha256: version.sha256,
                uploaded_at: version.created_at,
            })
            .collect();
        packages.push(PackagePayload {
            name: package.name,
            versions,
        });
    }

    Ok(packages)
}

/// `GET /{owner}/{repo}/packages`: the packages page of the web UI.
pub async fn page(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let packages = list_packages(&view.repository.id).await?;

    Ok(inertia::render(
        "Repositories/Packages",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            packages,
            can_admin => view.can_administer(),
        },
    ))
}

/// `GET /api/repositories/{owner}/{repo}/packages`: packages with their versions, for anyone who
/// can read the repository.
pub async fn index(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };
    let packages = list_packages(&repository.id).await?;

    Ok(Json(json!({ "packages": packages })).into_response())
}

/// `PUT /api/repositories/{owner}/{repo}/packages/{package}/{version}`: uploads (or replaces)
/// one version of a generic package. Needs a Bearer token with write access; the raw request
/// body is the package file (at most 50 MiB) and `?filename=` names it for downloads.
pub async fn upload(
    Params((owner, name, package, version)): Params<(String, String, String, String)>,
    Query(query): Query<UploadQuery>,
    mut request: Request,
) -> laravel::Result<Response> {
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
    let package_name = package.to_lowercase();
    if !store::valid_name(&package_name) {
        invalid!(name => "Package names use lowercase letters, digits, '.', '_' and '-', starting with a letter or digit.");
    }
    if !store::valid_version(&version) {
        invalid!(version => "Versions use letters, digits, '.', '_', '-' and '+' up to 64 characters.");
    }
    let filename = query
        .filename
        .clone()
        .unwrap_or_else(|| format!("{package_name}-{version}.bin"));
    if !store::valid_filename(&filename) {
        invalid!(filename => "Filenames use letters, digits, '.', '_' and '-' up to 120 characters.");
    }
    request.load_input().await?;
    let bytes = request.content().map(|content| content.to_vec()).unwrap_or_default();
    if bytes.is_empty() {
        invalid!(body => "The upload is empty.");
    }
    if bytes.len() > store::MAX_BYTES {
        invalid!(body => "Package uploads are limited to 50 MiB.");
    }

    let package_row = match Package::query()
        .filter(Package::repository_id.eq(repository.id) & Package::name.eq(&package_name))
        .first()
        .await?
    {
        Some(row) => row,
        None => {
            create!(Package {
                repository: &repository,
                name: package_name.as_str(),
            })
            .await?
        }
    };
    let (root, repository_id, package_id) = (store::root(), repository.id, package_row.id);
    let data = bytes.clone();
    let sha256 = blocking(move || Ok(store::store(&root, repository_id, package_id, &data)?)).await?;
    let size_bytes = bytes.len() as u64;
    let existing = PackageVersion::query()
        .filter(PackageVersion::package_id.eq(package_row.id) & PackageVersion::version.eq(&version))
        .first()
        .await?;
    match existing {
        Some(mut row) => {
            let old_sha = row.sha256.clone();
            update!(row {
                filename: filename.clone(),
                size_bytes: size_bytes,
                sha256: sha256.clone(),
                uploaded_by_id: Some(user.id),
            })
            .await?;
            if old_sha != sha256 {
                let (root, repository_id, package_id) = (store::root(), repository.id, package_row.id);
                blocking(move || {
                    store::remove(&root, repository_id, package_id, &old_sha)?;
                    Ok(())
                })
                .await?;
            }
        }
        None => {
            create!(PackageVersion {
                package: &package_row,
                version: version.as_str(),
                filename: filename.as_str(),
                size_bytes: size_bytes,
                sha256: sha256.as_str(),
                uploaded_by_id: Some(user.id),
            })
            .await?;
        }
    }

    Ok(Json(json!({
        "name": package_name,
        "version": version,
        "filename": filename,
        "size_bytes": size_bytes,
        "sha256": sha256,
    }))
    .into_response())
}

/// `GET /api/repositories/{owner}/{repo}/packages/{package}/{version}`: downloads one version's
/// bytes with its original filename.
pub async fn download(
    Params((owner, name, package, version)): Params<(String, String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };
    let package_name = package.to_lowercase();
    let Some(package_row) = Package::query()
        .filter(Package::repository_id.eq(repository.id) & Package::name.eq(&package_name))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let Some(row) = PackageVersion::query()
        .filter(PackageVersion::package_id.eq(package_row.id) & PackageVersion::version.eq(&version))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let (root, repository_id, package_id, sha) = (store::root(), repository.id, package_row.id, row.sha256.clone());
    let Some(bytes) = blocking(move || Ok(store::read(&root, repository_id, package_id, &sha))).await? else {
        return Ok(not_found());
    };
    let mut response = bytes.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(value) = header::HeaderValue::from_str(&format!("attachment; filename=\"{}\"", row.filename)) {
        response.headers_mut().insert(header::CONTENT_DISPOSITION, value);
    }

    Ok(response)
}

/// `DELETE /api/repositories/{owner}/{repo}/packages/{package}/{version}`: removes one version
/// and its stored bytes (write access required).
pub async fn destroy(
    Params((owner, name, package, version)): Params<(String, String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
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
    let package_name = package.to_lowercase();
    let Some(package_row) = Package::query()
        .filter(Package::repository_id.eq(repository.id) & Package::name.eq(&package_name))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let Some(row) = PackageVersion::query()
        .filter(PackageVersion::package_id.eq(package_row.id) & PackageVersion::version.eq(&version))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let (root, repository_id, package_id, sha) = (store::root(), repository.id, package_row.id, row.sha256.clone());
    row.delete().await?;
    blocking(move || {
        store::remove(&root, repository_id, package_id, &sha)?;
        Ok(())
    })
    .await?;

    Ok(Json(json!({ "deleted": true, "name": package_name, "version": version })).into_response())
}
