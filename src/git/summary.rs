use std::path::Path;

use serde::Serialize;

use super::browse::{self, CommitInfo};
use super::engine;
use super::error::GitError;
use crate::support::markdown;

#[derive(Serialize, Clone, Debug)]
pub struct BranchView {
    pub name: String,
    pub target: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct TagView {
    pub name: String,
    pub target: String,
    pub peeled: Option<String>,
}

/// Everything the repository overview page shows, read from the Git storage in one pass.
#[derive(Serialize, Clone, Debug)]
pub struct Snapshot {
    pub default_branch: String,
    pub branches: Vec<BranchView>,
    pub tags: Vec<TagView>,
    pub head: Option<CommitInfo>,
    pub commits: Vec<CommitInfo>,
    pub readme: Option<String>,
    /// Root directory of the default branch, shown as the file list on the overview page.
    pub tree: Option<browse::Directory>,
}

const README_NAMES: &[&str] = &[
    "README.md",
    "README",
    "README.markdown",
    "README.txt",
    "readme.md",
    "Readme.md",
];

pub fn snapshot(root: &Path, owner_id: u64, repository_id: u64, default_branch: &str) -> Result<Snapshot, GitError> {
    let repo = engine::open(root, owner_id, repository_id)?;
    let branches: Vec<BranchView> = engine::branches(&repo)?
        .into_iter()
        .map(|reference| BranchView {
            name: reference.short_name,
            target: reference.target.to_string(),
        })
        .collect();
    let tags: Vec<TagView> = engine::tags(&repo)?
        .into_iter()
        .map(|reference| TagView {
            name: reference.short_name,
            target: reference.target.to_string(),
            peeled: reference.peeled.map(|peeled| peeled.to_string()),
        })
        .collect();

    let head_commit = engine::resolve_commit(&repo, default_branch)?;
    let mut head = None;
    let mut commits = Vec::new();
    let mut readme = None;
    let mut tree = None;

    if let Some(commit) = head_commit {
        head = browse::commit_info(&repo, commit)?;
        commits = browse::history(&repo, commit, 0, 10)?.0;
        readme = read_readme(&repo, commit)?;
        tree = match browse::lookup(&repo, commit, "")? {
            browse::Lookup::Directory(directory) => Some(directory),
            _ => None,
        };
    }

    Ok(Snapshot {
        default_branch: default_branch.to_owned(),
        branches,
        tags,
        head,
        commits,
        readme,
        tree,
    })
}

fn read_readme(repo: &gix::Repository, commit: gix::hash::ObjectId) -> Result<Option<String>, GitError> {
    for name in README_NAMES {
        if let browse::Lookup::File(file) = browse::lookup(repo, commit, name)?
            && !file.binary
            && !file.truncated
        {
            return Ok(Some(markdown::render(&file.content)));
        }
    }

    Ok(None)
}
