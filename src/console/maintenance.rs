use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::git::{backup, blocking, engine, gc, lfs as lfs_store, maintenance, storage};
use crate::models::{LfsObject, Repository, User, Visibility};

/// Check that every reference resolves and every reachable object reads and parses cleanly.
/// Read-only: nothing is written to the repositories.
#[command("integrity:check")]
async fn integrity_check(
    /// Check only this repository id.
    #[arg(long)]
    repository: Option<u64>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let mut query = Repository::query();
    if let Some(id) = repository {
        query = query.filter(Repository::id.eq(id));
    }
    let rows = query.order_by(Repository::id).get().await?;
    if rows.is_empty() {
        console.info("No repositories to check.");

        return Ok(0);
    }

    let root = storage::root();
    let mut failed = 0u8;
    let mut checked = 0;
    for row in rows {
        checked += 1;
        let (owner_id, id) = (row.owner_id, row.id);
        let root = root.clone();
        match blocking(move || maintenance::check(&root, owner_id, id)).await {
            Ok(report) if report.is_clean() => {
                console.line(format!(
                    "ok      #{} {}: {} refs, {} objects ({} commits, {} trees, {} blobs, {} tags)",
                    row.id,
                    row.name,
                    report.refs_checked,
                    report.objects_checked,
                    report.commits,
                    report.trees,
                    report.blobs,
                    report.tags
                ));
            }
            Ok(report) => {
                failed = 1;
                console.line(format!(
                    "broken  #{} {}: {} problem(s)",
                    row.id,
                    row.name,
                    report.problems.len()
                ));
                for problem in report.problems.iter().take(20) {
                    console.error(format!("  {problem}"));
                }
            }
            Err(error) => {
                failed = 1;
                console.line(format!("broken  #{} {}: {error}", row.id, row.name));
            }
        }
    }
    console.info(format!("Checked {checked} repositories."));

    Ok(failed)
}

/// Copy every repository's bare Git directory and LFS objects into an empty directory together
/// with a manifest holding the size and sha256 of every file.
#[command("backup:create")]
async fn backup_create(
    /// Directory to write the backup into; must be empty or not exist yet.
    target: String,
    /// Back up only this repository id (default: every repository).
    #[arg(long)]
    repository: Option<u64>,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut query = Repository::query();
    if let Some(id) = repository {
        query = query.filter(Repository::id.eq(id));
    }
    let rows = query.order_by(Repository::id).get().await?;
    let pairs: Vec<(u64, u64)> = rows.iter().map(|row| (row.owner_id, row.id)).collect();
    let root = storage::root();
    let target_path = PathBuf::from(&target);
    let created_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default();

    let manifest = blocking(move || backup::create(&root, &target_path, &pairs, created_unix)).await?;
    console.success(format!(
        "Backed up {} repositories ({} files) to {target}",
        manifest.repositories.len(),
        manifest.files.len()
    ));

    Ok(())
}

/// Re-hash every file listed in a backup's manifest and list missing or changed files.
/// Nothing is modified.
#[command("backup:verify")]
async fn backup_verify(target: String, console: &mut Console) -> laravel::Result<u8> {
    let target_path = PathBuf::from(&target);
    let report = blocking(move || backup::verify(&target_path)).await?;
    if report.is_clean() {
        console.success(format!("{target}: {} files verified.", report.files_checked));

        return Ok(0);
    }
    for problem in &report.problems {
        console.error(format!("  {problem}"));
    }
    console.error(format!("{target}: {} problem(s) found.", report.problems.len()));

    Ok(1)
}

/// Verify a backup and copy its files back into the storage root. Files already present with the
/// same content are skipped; a different file at a destination stops the restore.
#[command("backup:restore")]
async fn backup_restore(target: String, console: &mut Console) -> laravel::Result<()> {
    let target_path = PathBuf::from(&target);
    let root = storage::root();
    let report = blocking(move || backup::restore(&target_path, &root)).await?;
    console.success(format!(
        "Restored {} files, skipped {} already present.",
        report.files_restored, report.files_skipped
    ));

    Ok(())
}

/// Prove a backup restores cleanly: verify the backup, restore it into a fresh temporary
/// directory (never the live storage root) and run the integrity check on every repository in
/// the manifest. The temporary directory is removed afterwards.
#[command("backup:exercise")]
async fn backup_exercise(target: String, console: &mut Console) -> laravel::Result<u8> {
    let target_path = PathBuf::from(&target);
    let recovery = std::env::temp_dir().join(format!(
        "gitferrum-recovery-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or(0)
    ));
    let recovery_path = recovery.clone();
    let result = blocking(move || backup::exercise(&target_path, &recovery_path)).await;
    let _ = std::fs::remove_dir_all(&recovery);
    let report = match result {
        Ok(report) => report,
        Err(error) => {
            console.error(format!("{target}: can't exercise the backup: {error}"));

            return Ok(1);
        }
    };
    for repository in &report.repositories {
        if repository.is_clean() {
            console.line(format!(
                "ok      #{} (owner {}): {} refs, {} objects",
                repository.repository_id, repository.owner_id, repository.refs_checked, repository.objects_checked
            ));
        } else {
            console.line(format!(
                "broken  #{} (owner {}): {} problem(s)",
                repository.repository_id,
                repository.owner_id,
                repository.problems.len()
            ));
            for problem in repository.problems.iter().take(20) {
                console.error(format!("  {problem}"));
            }
        }
    }
    console.info(format!(
        "Restored {} files into a temporary directory and checked {} repositories.",
        report.files_restored,
        report.repositories.len()
    ));

    Ok(if report.is_clean() { 0 } else { 1 })
}

/// Delete stored LFS objects that no reachable Git LFS pointer references, optionally for a
/// single repository. `--dry-run` only lists what would be removed.
#[command("lfs:prune")]
async fn lfs_prune(
    /// Prune only this repository id.
    #[arg(long)]
    repository: Option<u64>,
    /// List unreferenced objects without deleting anything.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut query = Repository::query();
    if let Some(id) = repository {
        query = query.filter(Repository::id.eq(id));
    }
    let rows = query.order_by(Repository::id).get().await?;
    let root = storage::root();
    for row in rows {
        let (owner_id, id) = (row.owner_id, row.id);
        let root_clone = root.clone();
        let referenced = blocking(move || {
            let repo = engine::open(&root_clone, owner_id, id)?;
            lfs_store::referenced_oids(&repo)
        })
        .await?;
        let objects = LfsObject::query()
            .filter(LfsObject::repository_id.eq(id))
            .order_by(LfsObject::id)
            .get()
            .await?;
        let unreferenced: Vec<LfsObject> = objects
            .into_iter()
            .filter(|object| !referenced.contains(&object.oid))
            .collect();
        if unreferenced.is_empty() {
            console.info(format!("#{} {}: no unreferenced LFS objects", id, row.name));
            continue;
        }
        if dry_run {
            for object in &unreferenced {
                console.line(format!(
                    "would remove {} ({} bytes) from #{} {}",
                    object.oid, object.size, id, row.name
                ));
            }
            console.info(format!(
                "#{} {}: {} unreferenced object(s) would be removed",
                id,
                row.name,
                unreferenced.len()
            ));
            continue;
        }
        let count = unreferenced.len();
        let mut bytes = 0i64;
        for object in unreferenced {
            let size = object.size;
            let oid = object.oid.clone();
            let root_clone = root.clone();
            blocking(move || lfs_store::remove_object(&root_clone, id, &oid)).await?;
            object.delete().await?;
            bytes += size;
        }
        console.success(format!(
            "#{} {}: removed {count} unreferenced object(s) ({bytes} bytes)",
            id, row.name
        ));
    }

    Ok(())
}

/// Delete loose Git objects that no reference reaches (pruning unreachable loose objects; packs
/// are left untouched). `--dry-run` only lists them.
#[command("repo:prune")]
async fn repo_prune(
    /// Prune only this repository id.
    #[arg(long)]
    repository: Option<u64>,
    /// List unreachable loose objects without deleting anything.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut query = Repository::query();
    if let Some(id) = repository {
        query = query.filter(Repository::id.eq(id));
    }
    let rows = query.order_by(Repository::id).get().await?;
    let root = storage::root();
    for row in rows {
        let (owner_id, id) = (row.owner_id, row.id);
        let root_clone = root.clone();
        let report = blocking(move || {
            let repo = engine::open(&root_clone, owner_id, id)?;
            gc::prune_loose(&repo, dry_run)
        })
        .await?;
        if report.removed.is_empty() {
            console.info(format!(
                "#{} {}: no unreachable loose objects ({} reachable, {} loose scanned)",
                id, row.name, report.reachable, report.scanned
            ));
            continue;
        }
        if dry_run {
            for oid in &report.removed {
                console.line(format!("would remove {} from #{} {}", oid, id, row.name));
            }
            console.info(format!(
                "#{} {}: {} unreachable loose object(s) would be removed ({} bytes)",
                id,
                row.name,
                report.removed.len(),
                report.bytes
            ));
            continue;
        }
        console.success(format!(
            "#{} {}: removed {} unreachable loose object(s) ({} bytes)",
            id,
            row.name,
            report.removed.len(),
            report.bytes
        ));
    }

    Ok(())
}

fn copy_tree(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let target = to.join(entry.file_name());
        if file_type.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if file_type.is_file() {
            std::fs::copy(entry.path(), target)?;
        }
    }

    Ok(())
}

/// Import an existing bare repository from the local filesystem into GitFerrum, creating a
/// repository for `owner` named `name` and copying every ref, object and pack of `path`.
#[command("repo:import")]
async fn repo_import(
    /// Username of the owning account.
    owner: String,
    /// Name of the new GitFerrum repository.
    name: String,
    /// Path of the existing bare Git repository to import.
    path: PathBuf,
    /// Visibility of the new repository: public (default) or private.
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
    let Some(owner_row) = User::first_where(User::username.eq(&owner)).await? else {
        console.error(format!("No such user: {owner}"));

        return Ok(1);
    };
    if !User::is_valid_username(&name) {
        console.error(format!("Invalid repository name: {name}"));

        return Ok(1);
    }
    if Repository::query()
        .filter(
            Repository::owner_id.eq(owner_row.id) & Repository::organization_id.is_null() & Repository::name.eq(&name),
        )
        .exists()
        .await?
    {
        console.error(format!("{owner} already has a repository named {name}"));

        return Ok(1);
    }
    if !path.is_dir() {
        console.error(format!("{} is not a directory", path.display()));

        return Ok(1);
    }
    let source = path.clone();
    let ok = blocking(move || {
        let repo = gix::open(&source)?;

        Ok(repo.is_bare())
    })
    .await;
    if !matches!(ok, Ok(true)) {
        console.error(format!("{} is not a bare Git repository", path.display()));

        return Ok(1);
    }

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
    let (source_root, owner_id, repository_id) = (root.clone(), owner_row.id, repository.id);
    let target = storage::repository_path(&source_root, owner_id, repository_id);
    let source_path = path.clone();
    let copied = blocking(move || {
        if target.exists() {
            return Ok(false);
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        copy_tree(&source_path, &target)?;

        Ok(true)
    })
    .await;
    if !matches!(copied, Ok(true)) || engine::open(&root, owner_id, repository_id).is_err() {
        let _ = repository.delete().await;
        console.error(format!("Could not copy {} into GitFerrum storage.", path.display()));

        return Ok(1);
    }
    let now: laravel::time::Timestamp = laravel::now().into();
    let mut repository = repository;
    update!(repository { pushed_at: Some(now) }).await?;
    console.info(format!(
        "Imported {} as #{} {}/{} ({}); push and clone it from the normal Git URLs.",
        path.display(),
        repository.id,
        owner,
        name,
        visibility.label().to_lowercase()
    ));

    Ok(0)
}

/// Pack every loose object of one repository into a new pack file and remove the loose files.
#[command("repo:repack")]
async fn repo_repack(owner: String, repo: String, console: &mut Console) -> laravel::Result<u8> {
    let Some(owner_row) = User::first_where(User::username.eq(&owner)).await? else {
        console.error(format!("No such user: {owner}"));

        return Ok(1);
    };
    let Some(repository) =
        Repository::first_where(Repository::owner_id.eq(owner_row.id) & Repository::name.eq(&repo)).await?
    else {
        console.error(format!("{owner} has no repository named {repo}"));

        return Ok(1);
    };
    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let report = blocking(move || {
        let target = engine::open(&root, owner_id, repository_id)?;

        crate::git::repack::repack(&target)
    })
    .await
    .map_err(laravel::Error::from)?;
    if report.objects == 0 {
        console.info(format!("{owner}/{repo}: no loose objects to repack."));
    } else {
        console.info(format!(
            "{owner}/{repo}: packed {} objects into {} ({} bytes), removed {} loose files.",
            report.objects,
            report.pack_name.as_deref().unwrap_or("?"),
            report.pack_bytes,
            report.loose_removed
        ));
    }

    Ok(0)
}

/// Retry failed webhook deliveries of active webhooks up to a cap of attempts.
#[command("webhooks:retry")]
async fn webhooks_retry(
    /// Maximum total attempts per delivery (default 3).
    #[arg(long, default_value = "3")]
    max_attempts: i32,
    /// Maximum deliveries retried in one run (default 100).
    #[arg(long, default_value = "100")]
    limit: u64,
    console: &mut Console,
) -> laravel::Result<u8> {
    let retried = crate::webhooks::retry_failed(limit, max_attempts).await?;
    console.info(format!(
        "Retried {retried} failed webhook deliveries (max {max_attempts} attempts)."
    ));

    Ok(0)
}

/// Run the SSH Git transport (clone/fetch with registered SSH keys and deploy keys).
#[command("ssh:serve")]
async fn ssh_serve(
    /// Address to listen on.
    #[arg(long, default_value = "127.0.0.1:2222")]
    bind: String,
    /// Path to the OpenSSH private host key.
    #[arg(long, default_value = "storage/ssh_host_ed25519_key")]
    host_key: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let key = match russh::keys::load_secret_key(&host_key, None) {
        Ok(key) => key,
        Err(error) => {
            console.error(format!("Could not load SSH host key {host_key}: {error}"));

            return Ok(1);
        }
    };
    let listener = match tokio::net::TcpListener::bind(&bind).await {
        Ok(listener) => listener,
        Err(error) => {
            console.error(format!("Could not bind {bind}: {error}"));

            return Ok(1);
        }
    };
    console.info(format!("SSH Git server listening on {bind}"));
    match crate::ssh::serve(listener, key).await {
        Ok(()) => Ok(0),
        Err(error) => {
            console.error(format!("SSH server stopped: {error}"));

            Ok(1)
        }
    }
}
