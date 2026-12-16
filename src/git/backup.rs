use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::error::GitError;
use super::storage;

/// Name of the manifest written next to the copied files in a backup directory.
pub const MANIFEST_NAME: &str = "gitferrum-backup.json";
/// The only manifest format this build reads and writes.
const MANIFEST_FORMAT: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub format: u32,
    pub created_unix: i64,
    pub repositories: Vec<BackupRepository>,
    pub files: Vec<BackupFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRepository {
    pub id: u64,
    pub owner_id: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFile {
    /// Path relative to the storage root (and to the backup directory), using `/` separators.
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Default, Clone)]
pub struct BackupReport {
    pub files_checked: usize,
    pub problems: Vec<String>,
}

impl BackupReport {
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
    }
}

#[derive(Debug, Default, Clone)]
pub struct RestoreReport {
    pub files_restored: usize,
    pub files_skipped: usize,
}

/// Copies the bare Git directory and LFS objects of the given `(owner_id, repository_id)` pairs
/// into `target` (which must be absent or empty), mirrors their paths relative to the storage
/// root, and writes a manifest with the size and sha256 of every file.
pub fn create(
    root: &Path,
    target: &Path,
    repositories: &[(u64, u64)],
    created_unix: i64,
) -> Result<BackupManifest, GitError> {
    if target.exists() && std::fs::read_dir(target).is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(GitError::invalid(
            "the backup target directory must be empty or not exist yet",
        ));
    }
    std::fs::create_dir_all(target)?;

    let mut manifest = BackupManifest {
        format: MANIFEST_FORMAT,
        created_unix,
        repositories: repositories
            .iter()
            .map(|&(owner_id, id)| BackupRepository { id, owner_id })
            .collect(),
        files: Vec::new(),
    };

    for &(owner_id, id) in repositories {
        let repository_directory = storage::repository_path(root, owner_id, id);
        if !repository_directory.is_dir() {
            return Err(GitError::NotFound);
        }
        collect_files(root, &repository_directory, target, &mut manifest.files)?;
        let lfs_directory = root.join("lfs").join(id.to_string());
        if lfs_directory.is_dir() {
            collect_files(root, &lfs_directory, target, &mut manifest.files)?;
        }
    }

    let manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|error| GitError::invalid(format!("can't encode the backup manifest: {error}")))?;
    std::fs::write(target.join(MANIFEST_NAME), manifest_json)?;

    Ok(manifest)
}

/// Re-hashes every file in the manifest; any missing file, size change or content change is a
/// problem. Nothing is modified.
pub fn verify(target: &Path) -> Result<BackupReport, GitError> {
    let manifest = read_manifest(target)?;
    let mut report = BackupReport::default();
    for file in &manifest.files {
        let Some(relative) = safe_relative(&file.path) else {
            report.problems.push(format!("unsafe path in manifest: {}", file.path));
            continue;
        };
        let path = target.join(&relative);
        if !path.is_file() {
            report.problems.push(format!("missing file: {}", file.path));
            continue;
        }
        let (size, sha256) = digest_file(&path)?;
        if size != file.size {
            report.problems.push(format!(
                "size changed: {} (manifest {}, on disk {size})",
                file.path, file.size
            ));
        } else if sha256 != file.sha256 {
            report.problems.push(format!("content changed: {}", file.path));
        } else {
            report.files_checked += 1;
        }
    }

    Ok(report)
}

/// Verifies the backup and copies its files back into the storage root. Files already present
/// with the same content are skipped; a destination file with different content stops the
/// restore instead of being overwritten.
pub fn restore(target: &Path, root: &Path) -> Result<RestoreReport, GitError> {
    let manifest = read_manifest(target)?;
    let report = verify(target)?;
    if let Some(problem) = report.problems.first() {
        return Err(GitError::invalid(format!("the backup does not verify: {problem}")));
    }

    let mut restored = 0;
    let mut skipped = 0;
    for file in &manifest.files {
        let relative = safe_relative(&file.path)
            .ok_or_else(|| GitError::invalid(format!("unsafe path in manifest: {}", file.path)))?;
        let source = target.join(&relative);
        let destination = root.join(&relative);
        if destination.is_file() {
            let (_, sha256) = digest_file(&destination)?;
            if sha256 == file.sha256 {
                skipped += 1;
                continue;
            }
            return Err(GitError::invalid(format!(
                "restore would overwrite a different file: {}",
                file.path
            )));
        }
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&source, &destination)?;
        restored += 1;
    }

    Ok(RestoreReport {
        files_restored: restored,
        files_skipped: skipped,
    })
}

/// One repository restored during a recovery exercise, with what the integrity check found.
#[derive(Debug, Clone)]
pub struct ExerciseRepository {
    pub owner_id: u64,
    pub repository_id: u64,
    pub refs_checked: usize,
    pub objects_checked: usize,
    pub problems: Vec<String>,
}

impl ExerciseRepository {
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
    }
}

/// The outcome of restoring a backup into a fresh directory and checking every repository.
#[derive(Debug, Default, Clone)]
pub struct ExerciseReport {
    pub files_restored: usize,
    pub repositories: Vec<ExerciseRepository>,
}

impl ExerciseReport {
    pub fn is_clean(&self) -> bool {
        self.repositories.iter().all(ExerciseRepository::is_clean)
    }
}

/// Proves that a backup restores cleanly without touching the live storage: verifies the
/// backup, restores it into `recovery_root` (which must be empty or absent), then runs the
/// integrity check on every repository listed in the manifest inside that directory.
pub fn exercise(target: &Path, recovery_root: &Path) -> Result<ExerciseReport, GitError> {
    let manifest = read_manifest(target)?;
    if recovery_root.exists() && std::fs::read_dir(recovery_root).is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(GitError::invalid(
            "the recovery directory must be empty or not exist yet",
        ));
    }
    let restored = restore(target, recovery_root)?;
    let mut report = ExerciseReport {
        files_restored: restored.files_restored,
        repositories: Vec::new(),
    };
    for repository in &manifest.repositories {
        let outcome = super::maintenance::check(recovery_root, repository.owner_id, repository.id);
        let (refs_checked, objects_checked, problems) = match outcome {
            Ok(integrity) => (integrity.refs_checked, integrity.objects_checked, integrity.problems),
            Err(error) => (0, 0, vec![format!("can't open the restored repository: {error}")]),
        };
        report.repositories.push(ExerciseRepository {
            owner_id: repository.owner_id,
            repository_id: repository.id,
            refs_checked,
            objects_checked,
            problems,
        });
    }

    Ok(report)
}

pub fn read_manifest(target: &Path) -> Result<BackupManifest, GitError> {
    let bytes = std::fs::read(target.join(MANIFEST_NAME))
        .map_err(|error| GitError::invalid(format!("can't read {MANIFEST_NAME} in the backup directory: {error}")))?;
    let manifest: BackupManifest = serde_json::from_slice(&bytes)
        .map_err(|error| GitError::invalid(format!("the backup manifest is not valid JSON: {error}")))?;
    if manifest.format != MANIFEST_FORMAT {
        return Err(GitError::invalid(format!(
            "unsupported backup manifest format {}",
            manifest.format
        )));
    }

    Ok(manifest)
}

fn collect_files(root: &Path, directory: &Path, target: &Path, files: &mut Vec<BackupFile>) -> Result<(), GitError> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_files(root, &path, target, files)?;
        } else if file_type.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| GitError::invalid("storage file is outside the storage root"))?;
            let path_text = relative
                .components()
                .map(|component| component.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let (size, sha256) = digest_file(&path)?;
            let copy = target.join(relative);
            if let Some(parent) = copy.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&path, &copy)?;
            files.push(BackupFile {
                path: path_text,
                size,
                sha256,
            });
        }
    }

    Ok(())
}

/// Only plain relative paths are allowed out of a manifest (`..`, roots and drive prefixes are
/// refused) so a crafted manifest can't write outside the target.
fn safe_relative(path: &str) -> Option<PathBuf> {
    let path = Path::new(path);
    if path.as_os_str().is_empty() || path.is_absolute() {
        return None;
    }
    if path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return None;
    }

    Some(path.to_path_buf())
}

fn digest_file(path: &Path) -> Result<(u64, String), GitError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut size = 0u64;
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        size += read as u64;
        hasher.update(&buffer[..read]);
    }

    Ok((size, hex::encode(hasher.finalize())))
}

#[cfg(test)]
mod tests {
    use super::safe_relative;

    #[test]
    fn manifests_may_only_name_plain_relative_paths() {
        assert!(safe_relative("users/1/2.git/HEAD").is_some());
        assert!(safe_relative("/etc/passwd").is_none());
        assert!(safe_relative("../escape").is_none());
        assert!(safe_relative("users/../../escape").is_none());
        assert!(safe_relative("").is_none());
    }
}
