use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::console::{Console, command};

use crate::git::{backup, blocking, maintenance, storage};
use crate::models::Repository;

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
