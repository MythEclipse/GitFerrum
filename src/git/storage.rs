use std::path::{Path, PathBuf};
use std::time::Duration;

use gix::lock::acquire::Fail;

use super::error::GitError;

/// The configured root that holds bare repositories (`GIT_STORAGE_PATH`).
pub fn root() -> PathBuf {
    let config = laravel::config();
    let configured = config.section::<crate::config::git::Git>().storage_path.clone();
    let path = Path::new(&configured);

    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    }
}

/// Where a repository's bare Git directory lives. The path is built from database ids only, so
/// no user-controlled text reaches the filesystem layout. Renames never move storage; an
/// ownership transfer moves the directory to the new owner's id (`engine::move_repository`).
pub fn repository_path(root: &Path, owner_id: u64, repository_id: u64) -> PathBuf {
    root.join("users")
        .join(owner_id.to_string())
        .join(format!("{repository_id}.git"))
}

/// Where the update lock for one repository lives. Pushes and other ref-updating operations hold
/// this lock so two updates can't interleave reference transactions.
pub fn lock_path(root: &Path, owner_id: u64, repository_id: u64) -> PathBuf {
    root.join("locks").join(format!("{owner_id}-{repository_id}.lock"))
}

/// An exclusive lock held for the duration of an update to one repository.
pub struct RepositoryLock {
    _marker: gix::lock::Marker,
}

impl RepositoryLock {
    /// Waits up to `wait` for the repository lock before giving up with `GitError::Locked`.
    pub fn acquire(root: &Path, owner_id: u64, repository_id: u64, wait: Duration) -> Result<Self, GitError> {
        let path = lock_path(root, owner_id, repository_id);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let marker = gix::lock::Marker::acquire_to_hold_resource(
            &path,
            Fail::AfterDurationWithBackoff(wait),
            None,
            Default::default(),
        )
        .map_err(|_| GitError::Locked)?;

        Ok(Self { _marker: marker })
    }
}
