use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::error::GitError;

/// Where one repository's LFS objects live: `storage/lfs/{repository_id}/aa/{oid}`.
pub fn object_path(root: &Path, repository_id: u64, oid: &str) -> PathBuf {
    root.join("lfs")
        .join(repository_id.to_string())
        .join(&oid[..2])
        .join(oid)
}

/// A sha256 object id: 64 lowercase hex characters.
pub fn valid_oid(oid: &str) -> bool {
    oid.len() == 64 && oid.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

/// The sha256 of `bytes` as lowercase hex: what an LFS oid must equal.
pub fn oid_of(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Stores `bytes` as the object `oid` after checking the content really hashes to `oid`. Returns
/// the object size. Storing an object that is already present rewrites nothing.
pub fn store(root: &Path, repository_id: u64, oid: &str, bytes: &[u8]) -> Result<u64, GitError> {
    if !valid_oid(oid) {
        return Err(GitError::invalid(
            "the LFS object id must be 64 lowercase hex characters",
        ));
    }
    if oid_of(bytes) != oid {
        return Err(GitError::invalid(
            "the uploaded content does not match the LFS object id",
        ));
    }
    let path = object_path(root, repository_id, oid);
    if !path.is_file() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("upload");
        {
            let mut file = std::fs::File::create(&temporary)?;
            file.write_all(bytes)?;
            file.sync_all()?;
        }
        std::fs::rename(&temporary, &path)?;
    }

    Ok(bytes.len() as u64)
}

/// Reads a stored object, or `None` when it isn't there.
pub fn read(root: &Path, repository_id: u64, oid: &str) -> Result<Option<Vec<u8>>, GitError> {
    if !valid_oid(oid) {
        return Ok(None);
    }
    let path = object_path(root, repository_id, oid);
    if !path.is_file() {
        return Ok(None);
    }

    Ok(Some(std::fs::read(path)?))
}

/// Whether the object's file exists on disk.
pub fn exists(root: &Path, repository_id: u64, oid: &str) -> bool {
    valid_oid(oid) && object_path(root, repository_id, oid).is_file()
}

/// Removes every LFS object stored for a repository (used when the repository is deleted).
pub fn remove(root: &Path, repository_id: u64) -> Result<(), GitError> {
    let directory = root.join("lfs").join(repository_id.to_string());
    if directory.is_dir() {
        std::fs::remove_dir_all(directory)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{oid_of, valid_oid};

    #[test]
    fn oids_are_sha256_hex() {
        assert_eq!(
            oid_of(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert!(valid_oid(&oid_of(b"hello")));
        assert!(!valid_oid("abc"));
        assert!(!valid_oid(
            "E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855"
        ));
        assert!(!valid_oid("../../etc/passwd"));
    }
}
