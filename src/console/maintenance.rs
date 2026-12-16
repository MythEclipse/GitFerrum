use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::console::{Console, command};

use crate::git::{backup, blocking, engine, gc, lfs as lfs_store, maintenance, storage};
use crate::models::{LfsObject, Repository};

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
