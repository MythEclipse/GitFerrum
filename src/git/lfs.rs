use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use gix::hash::ObjectId;
use gix::object::Kind;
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

/// Removes one stored object file. Returns whether a file was there to remove.
pub fn remove_object(root: &Path, repository_id: u64, oid: &str) -> Result<bool, GitError> {
    if !valid_oid(oid) {
        return Ok(false);
    }
    let path = object_path(root, repository_id, oid);
    if !path.is_file() {
        return Ok(false);
    }
    std::fs::remove_file(path)?;

    Ok(true)
}

/// Parses a Git LFS pointer blob (`version`, `oid sha256:...`, `size ...`) and returns the oid.
pub fn parse_pointer(data: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(data).ok()?;
    let mut lines = text.lines();
    if lines.next()? != "version https://git-lfs.github.com/spec/v1" {
        return None;
    }
    let mut oid: Option<String> = None;
    let mut has_size = false;
    for line in lines {
        if let Some(value) = line.strip_prefix("oid sha256:") {
            if !valid_oid(value) {
                return None;
            }
            oid = Some(value.to_owned());
        } else if line
            .strip_prefix("size ")
            .is_some_and(|value| value.parse::<u64>().is_ok())
        {
            has_size = true;
        }
    }

    if has_size { oid } else { None }
}

/// Every LFS oid referenced by a pointer blob among the objects reachable from the repository's
/// references.
pub fn referenced_oids(repo: &gix::Repository) -> Result<HashSet<String>, GitError> {
    let mut pending: Vec<ObjectId> = Vec::new();
    for reference in repo.references()?.all()? {
        let mut reference = reference?;
        match reference.target().try_id() {
            Some(id) => pending.push(id.to_owned()),
            None => pending.push(reference.peel_to_id()?.detach()),
        }
    }

    let mut seen: HashSet<ObjectId> = HashSet::new();
    let mut referenced: HashSet<String> = HashSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let Ok(object) = repo.find_object(id) else {
            continue;
        };
        match object.kind {
            Kind::Commit => {
                if let Ok(commit) = object.try_into_commit() {
                    pending.extend(commit.parent_ids().map(|parent| parent.detach()));
                    if let Ok(tree) = commit.tree_id() {
                        pending.push(tree.detach());
                    }
                }
            }
            Kind::Tree => {
                if let Ok(tree) = object.try_into_tree() {
                    for entry in tree.iter().flatten() {
                        pending.push(entry.id().detach());
                    }
                }
            }
            Kind::Blob => {
                if let Ok(blob) = object.try_into_blob()
                    && let Some(oid) = parse_pointer(&blob.data)
                {
                    referenced.insert(oid);
                }
            }
            Kind::Tag => {
                if let Ok(target) = object.try_into_tag().and_then(|tag| tag.target_id()) {
                    pending.push(target.detach());
                }
            }
        }
    }

    Ok(referenced)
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
    use super::{oid_of, parse_pointer, valid_oid};

    #[test]
    fn pointers_need_a_version_an_oid_and_a_size() {
        let oid = oid_of(b"hello");
        let pointer = format!("version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize 5\n");
        assert_eq!(parse_pointer(pointer.as_bytes()), Some(oid.clone()));
        let no_size = format!("version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\n");
        assert_eq!(parse_pointer(no_size.as_bytes()), None);
        let bad_version = format!("version https://example.com/v1\noid sha256:{oid}\nsize 5\n");
        assert_eq!(parse_pointer(bad_version.as_bytes()), None);
        assert_eq!(parse_pointer(b"just some text\n"), None);
    }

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
