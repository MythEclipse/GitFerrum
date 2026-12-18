use std::path::PathBuf;

use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::git::{mirror as git_mirror, storage};
use crate::models::{Repository, RepositoryMirror, User};

#[laravel::input]
#[validate(authenticated)]
pub struct MirrorInput {
    #[validate(required, max_length(4096))]
    pub source_path: String,
}

/// `PATCH /{owner}/{repo}/mirror`: repository administrators point the pull mirror at a local
/// bare repository path or a remote Git URL.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<MirrorInput>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;
    let source = form.source_path.trim().to_owned();
    if git_mirror::is_remote(&source) {
        if !git_mirror::valid_remote(&source) {
            invalid!(source_path => "That is not a supported Git URL.");
        }
    } else {
        let path = PathBuf::from(&source);
        let is_bare = crate::git::blocking(move || {
            let repo = gix::open(&path)?;

            Ok(repo.is_bare())
        })
        .await
        .unwrap_or(false);
        if !is_bare {
            invalid!(source_path => "That path is not a local bare Git repository.");
        }
    }

    if let Some(mut mirror) = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id)).await? {
        update!(mirror {
            source_path: source.as_str(),
            last_error: None::<String>
        })
        .await?;
    } else {
        create!(RepositoryMirror {
            repository: &repository,
            source_path: source.as_str(),
            last_synced_at: None,
            last_error: None,
        })
        .await?;
    }
    crate::audit::record(
        &user,
        "repository.mirror_updated",
        format!("Updated mirror of {}/{}", username, name),
    )
    .await?;

    Ok(Redirect::back().with("status", "Mirror source saved."))
}

/// `POST /{owner}/{repo}/mirror/sync`: repository administrators pull the source's branches and
/// tags now; a failure is stored on the mirror row (`last_error`) for the settings page.
pub async fn sync(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;
    let Some(mirror) = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id)).await? else {
        return Ok(Redirect::back().with("status", "No mirror source is configured."));
    };
    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let source = mirror.source_path.clone();
    let result = crate::git::blocking(move || {
        let target = crate::git::engine::open(&root, owner_id, repository_id)?;

        git_mirror::sync(&source, &target)
    })
    .await;
    let mut mirror = mirror;
    match result {
        Ok(report) => {
            update!(mirror {
                last_synced_at: Some(laravel::now()),
                last_error: None::<String>,
            })
            .await?;
            crate::audit::record(
                &user,
                "repository.mirrored",
                format!(
                    "Synced mirror of {}/{}: {} refs updated, {} deleted, {} object files copied",
                    username, name, report.refs_updated, report.refs_deleted, report.objects_copied
                ),
            )
            .await?;

            Ok(Redirect::back().with(
                "status",
                format!(
                    "Mirror synced: {} refs updated, {} deleted.",
                    report.refs_updated, report.refs_deleted
                ),
            ))
        }
        Err(error) => {
            update!(mirror {
                last_error: Some(error.to_string())
            })
            .await?;

            Ok(Redirect::back().with("status", format!("Mirror sync failed: {error}")))
        }
    }
}

/// `DELETE /{owner}/{repo}/mirror`: repository administrators stop mirroring the repository.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;
    if let Some(mirror) = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id)).await? {
        mirror.delete().await?;
        crate::audit::record(
            &user,
            "repository.mirror_removed",
            format!("Removed mirror of {}/{}", username, name),
        )
        .await?;
    }

    Ok(Redirect::back().with("status", "Mirror removed."))
}

#[derive(serde::Serialize)]
pub struct MirrorRow {
    pub source_path: String,
    pub last_synced_at: Option<Timestamp>,
    pub last_error: Option<String>,
}
