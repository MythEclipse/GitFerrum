use std::collections::HashSet;
use std::fs;
use std::path::Path;

use gix::hash::ObjectId;
use gix::object::Kind;

use super::error::GitError;

/// What a loose-object prune did, or would do with `dry_run`.
#[derive(Debug, Default)]
pub struct PruneReport {
    /// Objects reachable from the repository's references.
    pub reachable: usize,
    /// Loose object files found on disk.
    pub scanned: usize,
    /// Ids of the unreachable loose objects removed (or listed, in a dry run).
    pub removed: Vec<ObjectId>,
    /// Total byte size of `removed`.
    pub bytes: u64,
}

/// Every object reachable from the repository's references: commits and their parents, the trees
/// they point at, every nested tree entry, and annotated tags (peeled to their target).
pub fn reachable_objects(repo: &gix::Repository) -> Result<HashSet<ObjectId>, GitError> {
    let mut pending: Vec<ObjectId> = Vec::new();
    for reference in repo.references()?.all()? {
        let mut reference = reference?;
        match reference.target().try_id() {
            Some(id) => pending.push(id.to_owned()),
            None => pending.push(reference.peel_to_id()?.detach()),
        }
    }

    let mut seen: HashSet<ObjectId> = HashSet::new();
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
            Kind::Tag => {
                if let Ok(target) = object.try_into_tag().and_then(|tag| tag.target_id()) {
                    pending.push(target.detach());
                }
            }
            Kind::Blob => {}
        }
    }

    Ok(seen)
}

/// Deletes loose object files that no reference can reach. Packed objects are left alone (there
/// is nothing to delete in a pack), and an unreachable object that also exists in a pack simply
/// disappears from the loose store. With `dry_run`, nothing is deleted: `removed` lists what
/// would go.
pub fn prune_loose(repo: &gix::Repository, dry_run: bool) -> Result<PruneReport, GitError> {
    let reachable = reachable_objects(repo)?;
    let objects_dir = repo.path().join("objects");
    let mut report = PruneReport {
        reachable: reachable.len(),
        ..PruneReport::default()
    };
    let mut empty_dirs: Vec<std::path::PathBuf> = Vec::new();
    for (id, path) in loose_objects(&objects_dir)? {
        report.scanned += 1;
        if reachable.contains(&id) {
            continue;
        }
        let size = fs::metadata(&path)?.len();
        if !dry_run {
            fs::remove_file(&path)?;
            if let Some(parent) = path.parent() {
                empty_dirs.push(parent.to_owned());
            }
        }
        report.removed.push(id);
        report.bytes += size;
    }
    if !dry_run {
        for dir in empty_dirs {
            if fs::read_dir(&dir).is_ok_and(|mut entries| entries.next().is_none()) {
                let _ = fs::remove_dir(&dir);
            }
        }
    }

    Ok(report)
}

/// Ids and paths of the loose objects under an `objects/` directory (`xx/yyyy…` layout).
fn loose_objects(objects_dir: &Path) -> Result<Vec<(ObjectId, std::path::PathBuf)>, GitError> {
    let mut loose = Vec::new();
    if !objects_dir.is_dir() {
        return Ok(loose);
    }
    for entry in fs::read_dir(objects_dir)? {
        let entry = entry?;
        let Some(fanout) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if fanout.len() != 2 || !fanout.chars().all(|ch| ch.is_ascii_hexdigit()) || !entry.path().is_dir() {
            continue;
        }
        for object in fs::read_dir(entry.path())? {
            let object = object?;
            let Some(name) = object.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if name.len() != 38 || !name.chars().all(|ch| ch.is_ascii_hexdigit()) {
                continue;
            }
            let Ok(id) = ObjectId::from_hex(format!("{fanout}{name}").as_bytes()) else {
                continue;
            };
            loose.push((id, object.path()));
        }
    }

    Ok(loose)
}
