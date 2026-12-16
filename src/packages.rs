use std::path::PathBuf;

use sha2::{Digest, Sha256};

use crate::git::storage;

/// Largest upload accepted for one package version (50 MiB).
pub const MAX_BYTES: usize = 50 * 1024 * 1024;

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

/// Writes the bytes for one version and returns their sha256. The file is written next to the
/// final name first and renamed into place so readers never see a partial upload.
pub fn store(root: &std::path::Path, repository_id: u64, package_id: u64, bytes: &[u8]) -> std::io::Result<String> {
    let sha256 = digest(bytes);
    let path = version_path(root, repository_id, package_id, &sha256);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("partial");
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(&temporary, &path)?;

    Ok(sha256)
}

/// Reads the bytes stored for `sha256`, or `None` when the file is missing.
pub fn read(root: &std::path::Path, repository_id: u64, package_id: u64, sha256: &str) -> Option<Vec<u8>> {
    std::fs::read(version_path(root, repository_id, package_id, sha256)).ok()
}

/// Removes the stored bytes for `sha256`; a missing file is not an error.
pub fn remove(root: &std::path::Path, repository_id: u64, package_id: u64, sha256: &str) -> std::io::Result<()> {
    let path = version_path(root, repository_id, package_id, sha256);
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// The packages storage root under the configured Git storage path.
pub fn root() -> PathBuf {
    storage::root().join("packages")
}
