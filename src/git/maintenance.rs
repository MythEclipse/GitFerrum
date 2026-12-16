use std::collections::HashSet;
use std::path::Path;

use gix::hash::ObjectId;
use gix::object::Kind;
use serde::Serialize;

use super::engine;
use super::error::GitError;

/// What an integrity check found. `problems` is empty when the repository is clean.
#[derive(Debug, Default, Clone, Serialize)]
pub struct IntegrityReport {
    pub refs_checked: usize,
    pub objects_checked: usize,
    pub commits: usize,
    pub trees: usize,
    pub blobs: usize,
    pub tags: usize,
    pub problems: Vec<String>,
}

impl IntegrityReport {
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
    }
}

/// Walks every reference and every object reachable from them, reading and parsing each object
/// (commits, trees, blobs, tags). Read-only: nothing in the repository is written or changed.
pub fn check(root: &Path, owner_id: u64, repository_id: u64) -> Result<IntegrityReport, GitError> {
    let repo = engine::open(root, owner_id, repository_id)?;
    let mut report = IntegrityReport::default();
    let mut pending: Vec<ObjectId> = Vec::new();
    for reference in repo.references()?.all()? {
        let mut reference = match reference {
            Ok(reference) => reference,
            Err(error) => {
                report.problems.push(format!("unreadable reference: {error}"));
                continue;
            }
        };
        report.refs_checked += 1;
        match reference.target().try_id() {
            Some(id) => pending.push(id.to_owned()),
            None => match reference.peel_to_id() {
                Ok(id) => pending.push(id.detach()),
                Err(error) => report
                    .problems
                    .push(format!("{}: can't resolve its target: {error}", reference.name())),
            },
        }
    }

    let mut seen: HashSet<ObjectId> = HashSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let object = match repo.find_object(id) {
            Ok(object) => object,
            Err(error) => {
                report.problems.push(format!("{id}: can't read object: {error}"));
                continue;
            }
        };
        report.objects_checked += 1;
        match object.kind {
            Kind::Commit => {
                report.commits += 1;
                match object.try_into_commit() {
                    Ok(commit) => {
                        pending.extend(commit.parent_ids().map(|parent| parent.detach()));
                        match commit.tree_id() {
                            Ok(tree) => pending.push(tree.detach()),
                            Err(error) => report.problems.push(format!("{id}: bad commit header: {error}")),
                        }
                    }
                    Err(error) => report.problems.push(format!("{id}: malformed commit: {error}")),
                }
            }
            Kind::Tree => {
                report.trees += 1;
                match object.try_into_tree() {
                    Ok(tree) => {
                        for entry in tree.iter() {
                            match entry {
                                Ok(entry) => pending.push(entry.id().detach()),
                                Err(error) => {
                                    report.problems.push(format!("{id}: malformed tree entry: {error}"));
                                    break;
                                }
                            }
                        }
                    }
                    Err(error) => report.problems.push(format!("{id}: malformed tree: {error}")),
                }
            }
            Kind::Blob => report.blobs += 1,
            Kind::Tag => {
                report.tags += 1;
                match object.try_into_tag() {
                    Ok(tag) => match tag.target_id() {
                        Ok(target) => pending.push(target.detach()),
                        Err(error) => report.problems.push(format!("{id}: bad tag header: {error}")),
                    },
                    Err(error) => report.problems.push(format!("{id}: malformed tag: {error}")),
                }
            }
        }
    }

    Ok(report)
}
