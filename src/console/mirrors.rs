use std::path::PathBuf;
use std::time::Duration;

use laravel::console::{Console, command};
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::git::storage::RepositoryLock;
use crate::git::{blocking, engine, mirror as git_mirror, storage};
use crate::models::{Repository, RepositoryMirror, User, Visibility};

/// Add a repository for `owner` and point its pull mirror at `source` (a local bare repository
/// path or a remote Git URL). An existing repository of that name gets the mirror configured
/// instead, so the command can be re-run safely.
#[command("mirrors:add")]
async fn mirrors_add(
    /// Username of the owning account.
    owner: String,
    /// Name of the GitFerrum repository.
    name: String,
    /// Local bare repository path or remote Git URL (https://, ssh://, git@host:path).
    source: String,
    /// Visibility of a newly created repository: public (default) or private.
    #[arg(long, default_value = "public")]
    visibility: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let visibility = match visibility.as_str() {
        "public" => Visibility::Public,
        "private" => Visibility::Private,
        _ => {
            console.error("Visibility must be `public` or `private`.");

            return Ok(1);
        }
    };
    let source = source.trim().to_owned();
    if git_mirror::is_remote(&source) {
        if !git_mirror::valid_remote(&source) {
            console.error(format!("Unsupported mirror source URL: {source}"));

            return Ok(1);
        }
    } else {
        let path = PathBuf::from(&source);
        let is_bare = blocking(move || {
            let repo = gix::open(&path)?;

            Ok(repo.is_bare())
        })
        .await
        .unwrap_or(false);
        if !is_bare {
            console.error(format!(
                "{source} is not a local bare Git repository or a supported Git URL"
            ));

            return Ok(1);
        }
    }
    let Some(owner_row) = User::first_where(User::username.eq(&owner)).await? else {
        console.error(format!("No such user: {owner}"));

        return Ok(1);
    };
    if !User::is_valid_username(&name) {
        console.error(format!("Invalid repository name: {name}"));

        return Ok(1);
    }
    let repository = if let Some(row) = Repository::query()
        .filter(
            Repository::owner_id.eq(owner_row.id) & Repository::organization_id.is_null() & Repository::name.eq(&name),
        )
        .first()
        .await?
    {
        row
    } else {
        let repository = create!(Repository {
            owner: &owner_row,
            name: name.as_str(),
            description: None,
            visibility: visibility,
            default_branch: "main",
            archived_at: None,
            pushed_at: None,
        })
        .await?;
        let root = storage::root();
        let (owner_id, repository_id) = (owner_row.id, repository.id);
        if let Err(error) = blocking(move || engine::init_bare(&root, owner_id, repository_id)).await {
            let _ = repository.delete().await;
            console.error(format!("Could not create the bare repository: {error}"));

            return Ok(1);
        }
        repository
    };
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
    console.success(format!("Mirror of {owner}/{name} configured from {source}"));

    Ok(0)
}

/// Sync every configured pull mirror: fetch each source's branches and tags into its repository,
/// record the last sync time or error on the mirror row, and update the repository's default
/// branch when the source reports a different one. Intended to run from the scheduler or cron.
#[command("mirrors:sync")]
async fn mirrors_sync(
    /// Sync only the mirror of this repository id.
    #[arg(long)]
    repository: Option<u64>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let mut query = RepositoryMirror::query();
    if let Some(id) = repository {
        query = query.filter(RepositoryMirror::repository_id.eq(id));
    }
    let mirrors = query.order_by(RepositoryMirror::id).get().await?;
    if mirrors.is_empty() {
        console.info("No mirrors to sync.");

        return Ok(0);
    }

    let root = storage::root();
    let mut synced = 0;
    let mut failed = 0;
    for mut mirror in mirrors {
        let Some(repository) = Repository::first_where(Repository::id.eq(mirror.repository_id)).await? else {
            continue;
        };
        if repository.is_archived() {
            console.info(format!("#{} {}: archived, skipped", repository.id, repository.name));
            continue;
        }
        let (owner_id, repository_id) = (repository.owner_id, repository.id);
        let source = mirror.source_path.clone();
        let root_clone = root.clone();
        let result = blocking(move || {
            let _lock = RepositoryLock::acquire(&root_clone, owner_id, repository_id, Duration::from_secs(60))?;
            let target = engine::open(&root_clone, owner_id, repository_id)?;

            git_mirror::sync(&source, &target)
        })
        .await;
        match result {
            Ok(report) => {
                update!(mirror {
                    last_synced_at: Some(laravel::now()),
                    last_error: None::<String>,
                })
                .await?;
                let mut repository = repository;
                let mut changes = Vec::new();
                if let Some(branch) = report.default_branch.as_deref()
                    && repository.default_branch != branch
                {
                    let branch = branch.to_owned();
                    update!(repository {
                        default_branch: branch.as_str()
                    })
                    .await?;
                    changes.push(format!("default branch -> {branch}"));
                }
                if report.refs_updated > 0 || report.refs_deleted > 0 {
                    let now: Timestamp = laravel::now().into();
                    update!(repository { pushed_at: Some(now) }).await?;
                }
                let extra = if changes.is_empty() {
                    String::new()
                } else {
                    format!(", {}", changes.join(", "))
                };
                console.success(format!(
                    "#{} {}: {} refs updated, {} deleted{}",
                    repository_id, repository.name, report.refs_updated, report.refs_deleted, extra
                ));
                crate::audit::record_system(
                    "repository.mirrored",
                    format!(
                        "Synced mirror of {}#{}: {} refs updated, {} deleted",
                        repository.name, repository.id, report.refs_updated, report.refs_deleted
                    ),
                )
                .await?;
                synced += 1;
            }
            Err(error) => {
                failed += 1;
                update!(mirror {
                    last_error: Some(error.to_string())
                })
                .await?;
                console.error(format!(
                    "#{} {}: mirror sync failed: {error}",
                    repository_id, repository.name
                ));
            }
        }
    }
    console.info(format!("Synced {synced} mirror(s), {failed} failed."));

    Ok(if failed > 0 { 1 } else { 0 })
}
