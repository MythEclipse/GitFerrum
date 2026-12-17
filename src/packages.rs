use std::path::PathBuf;

use laravel::config::filesystems::{DiskConfig, Filesystems};
use laravel::storage::Disk;
use sha2::{Digest, Sha256};

use crate::git::GitError;
use crate::git::storage;

/// Largest upload accepted for one package version (50 MiB).
pub const MAX_BYTES: usize = 50 * 1024 * 1024;

/// Largest object the registry reads back into memory in one piece. The bytes are held whole
/// by the callers anyway (a response body is bytes), so this only bounds a runaway read.
const MAX_OBJECT_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Package and version names: lowercase letters, digits, `.`, `_` and `-`, starting with a
/// letter or digit.
pub fn valid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 100 {
        return false;
    }
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && characters.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || matches!(character, '.' | '_' | '-')
        })
}

/// Version strings: letters, digits, `.`, `_`, `-` and `+`, at most 64 characters.
pub fn valid_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= 64
        && version
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | '+'))
}

/// Upload filenames: letters, digits, `.`, `_` and `-`, at most 120 characters.
pub fn valid_filename(filename: &str) -> bool {
    !filename.is_empty()
        && filename.len() <= 120
        && filename
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-'))
}

/// The hex sha256 of an upload.
pub fn digest(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Where one uploaded version's bytes live.
pub fn version_path(root: &std::path::Path, repository_id: u64, package_id: u64, sha256: &str) -> PathBuf {
    root.join("packages")
        .join(repository_id.to_string())
        .join(package_id.to_string())
        .join(format!("{sha256}.bin"))
}

/// The S3-compatible disk the registry blobs live on, when one is configured.
///
/// `AWS_BUCKET` (through the framework's `s3` disk, `filesystems.s3`) turns this on. With no
/// bucket the bytes stay on the local filesystem under `GIT_STORAGE_PATH`, exactly as before,
/// which is what every test and a disk-only deployment get.
fn object_disk() -> Option<Disk> {
    let config = laravel::config();
    let filesystems = config.section::<Filesystems>();
    let configured = matches!(
        filesystems.disks.get("s3"),
        Some(DiskConfig::S3(disk)) if !disk.bucket.is_empty()
    );
    if !configured {
        return None;
    }
    laravel::storage::disk("s3").ok()
}

/// The object key for one version's bytes. It mirrors the on-disk layout relative to the storage
/// root (`<namespace>/packages/<repository_id>/<package_id>/<sha256>.bin`), so a bucket and a
/// filesystem root hold the same tree and moving between them is a copy.
pub fn object_key(root: &std::path::Path, repository_id: u64, package_id: u64, sha256: &str) -> String {
    let head = root
        .strip_prefix(storage::root())
        .ok()
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        .filter(|relative| !relative.is_empty())
        .or_else(|| root.file_name().map(|name| name.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "blobs".to_owned());

    format!("{head}/packages/{repository_id}/{package_id}/{sha256}.bin")
}

/// An object-store failure. Reported as an I/O error so it surfaces as a `500`: the storage
/// being unreachable is the server's problem, not the caller's.
fn object_error(action: &str, key: &str, error: impl std::fmt::Display) -> GitError {
    GitError::Io(std::io::Error::other(format!(
        "the object store {action} of `{key}` failed: {error}"
    )))
}

/// Writes the bytes for one version and returns their sha256. With an object store configured
/// the bytes go to the S3 bucket; otherwise the file is written next to the final name first
/// and renamed into place so readers never see a partial upload.
pub async fn store(
    root: &std::path::Path,
    repository_id: u64,
    package_id: u64,
    bytes: &[u8],
) -> Result<String, GitError> {
    let sha256 = digest(bytes);

    if let Some(disk) = object_disk() {
        let key = object_key(root, repository_id, package_id, &sha256);
        disk.put(key.as_str(), bytes.to_vec())
            .await
            .map_err(|error| object_error("put", &key, error))?;

        return Ok(sha256);
    }

    let path = version_path(root, repository_id, package_id, &sha256);
    let data = bytes.to_vec();
    crate::git::blocking(move || {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("partial");
        std::fs::write(&temporary, &data)?;
        std::fs::rename(&temporary, &path)?;

        Ok(())
    })
    .await?;

    Ok(sha256)
}

/// Reads the bytes stored for `sha256`, or `None` when the object is missing.
pub async fn read(
    root: &std::path::Path,
    repository_id: u64,
    package_id: u64,
    sha256: &str,
) -> Result<Option<Vec<u8>>, GitError> {
    if let Some(disk) = object_disk() {
        let key = object_key(root, repository_id, package_id, sha256);

        return match disk.get_with_limit(&key, MAX_OBJECT_BYTES).await {
            Ok(bytes) => Ok(Some(bytes.to_vec())),
            Err(error) if error.is::<laravel::storage::NotFound>() => Ok(None),
            Err(error) => Err(object_error("get", &key, error)),
        };
    }

    let path = version_path(root, repository_id, package_id, sha256);
    crate::git::blocking(move || Ok(std::fs::read(path).ok())).await
}

/// Removes the stored bytes for `sha256`; a missing object is not an error.
pub async fn remove(root: &std::path::Path, repository_id: u64, package_id: u64, sha256: &str) -> Result<(), GitError> {
    if let Some(disk) = object_disk() {
        let key = object_key(root, repository_id, package_id, sha256);

        return match disk.delete(&key).await {
            Ok(()) => Ok(()),
            Err(error) if error.is::<laravel::storage::NotFound>() => Ok(()),
            Err(error) => Err(object_error("delete", &key, error)),
        };
    }

    let path = version_path(root, repository_id, package_id, sha256);
    crate::git::blocking(move || match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    })
    .await
}

/// The packages storage root under the configured Git storage path.
pub fn root() -> PathBuf {
    storage::root().join("packages")
}
