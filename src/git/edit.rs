use gix::actor::Signature;
use gix::hash::ObjectId;
use gix::object::tree::EntryKind;
use gix::refs::transaction::{PreviousValue, RefEdit};
use gix::refs::{FullName, Target};

use super::browse;
use super::error::GitError;

/// The result of committing a change made in the web editor.
#[derive(Debug, Clone)]
pub struct CommitOutcome {
    pub commit: ObjectId,
    pub branch: String,
}

/// A single change to the tree of a branch: write a file (create or overwrite) or delete one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    Upsert {
        path: String,
        content: Vec<u8>,
        executable: bool,
    },
    Delete {
        path: String,
    },
}

impl Edit {
    pub fn path(&self) -> &str {
        match self {
            Self::Upsert { path, .. } | Self::Delete { path } => path,
        }
    }
}

/// Commits `edits` onto `branch` in one new commit by `actor`. When `branch` doesn't exist and
/// `create_branch` is set, the commit becomes a root commit (no parent) and the branch is created
/// at it — how the editor fills an empty repository. Otherwise the branch must exist and is
/// updated only if it still points at the commit the edits were built on, so a concurrent push
/// is never silently overwritten.
pub fn commit_edits(
    repo: &gix::Repository,
    branch: &str,
    edits: &[Edit],
    actor: &Signature,
    message: &str,
    create_branch: bool,
) -> Result<CommitOutcome, GitError> {
    let reference = format!("refs/heads/{branch}");
    let head = super::engine::resolve_commit(repo, &reference)?;
    if head.is_none() && !create_branch {
        return Err(GitError::invalid(format!("branch `{branch}` doesn't exist")));
    }
    if edits.is_empty() {
        return Err(GitError::invalid("there are no changes to commit"));
    }

    let parent_tree = match head {
        Some(head) => repo.find_commit(head)?.tree_id()?.detach(),
        None => repo.empty_tree().id,
    };
    let mut editor = repo.edit_tree(parent_tree)?;
    for edit in edits {
        match edit {
            Edit::Upsert {
                path,
                content,
                executable,
            } => {
                let blob = repo.write_blob(content)?.detach();
                let kind = if *executable {
                    EntryKind::BlobExecutable
                } else {
                    EntryKind::Blob
                };
                editor.upsert(path.as_str(), kind, blob)?;
            }
            Edit::Delete { path } => {
                editor.remove(path.as_str())?;
            }
        }
    }
    let tree = editor.write()?.detach();

    let mut committer_buf = gix::date::parse::TimeBuf::default();
    let mut author_buf = gix::date::parse::TimeBuf::default();
    let committer = actor.to_ref(&mut committer_buf);
    let author = actor.to_ref(&mut author_buf);
    let parents: Vec<ObjectId> = head.into_iter().collect();
    let commit = repo.new_commit_as(committer, author, message, tree, parents)?.id;

    let name = FullName::try_from(reference).map_err(|_| GitError::invalid("invalid branch name"))?;
    let previous = match head {
        Some(head) => PreviousValue::MustExistAndMatch(Target::Object(head)),
        None => PreviousValue::MustNotExist,
    };
    repo.edit_reference(RefEdit::update(
        name,
        Target::Object(commit),
        previous,
        format!(
            "commit on {branch} from the web editor: {}",
            message.lines().next().unwrap_or(message)
        ),
    ))?;

    Ok(CommitOutcome {
        commit,
        branch: branch.to_owned(),
    })
}

/// Whether `refs/heads/{branch}` points at a commit.
pub fn branch_exists(repo: &gix::Repository, branch: &str) -> Result<bool, GitError> {
    Ok(super::engine::resolve_commit(repo, &format!("refs/heads/{branch}"))?.is_some())
}

/// Whether the repository has any branch at all.
pub fn has_branches(repo: &gix::Repository) -> Result<bool, GitError> {
    Ok(!super::engine::branches(repo)?.is_empty())
}

/// Reads the text of the file at `path` on `branch` for the editor. Returns `None` when the
/// branch or path is missing, or when the entry is a symlink, binary, or oversized blob.
pub fn editable_file(
    repo: &gix::Repository,
    branch: &str,
    path: &str,
) -> Result<Option<browse::FileContent>, GitError> {
    let Some(commit) = super::engine::resolve_commit(repo, &format!("refs/heads/{branch}"))? else {
        return Ok(None);
    };

    match browse::lookup(repo, commit, path)? {
        browse::Lookup::File(file) if file.mode == "file" && !file.binary && !file.truncated => Ok(Some(file)),
        _ => Ok(None),
    }
}

/// The blob id of `path` on `branch` right now (the old value an editor submit is based on).
pub fn file_oid(repo: &gix::Repository, branch: &str, path: &str) -> Result<Option<ObjectId>, GitError> {
    let Some(commit) = super::engine::resolve_commit(repo, &format!("refs/heads/{branch}"))? else {
        return Ok(None);
    };

    browse::blob_id_at(repo, commit, path)
}

/// The kind of the entry at `path` on `branch`: `Some("file")`, `Some("directory")`,
/// `Some("symlink")`, `Some("submodule")`, or `None`.
pub fn entry_kind(repo: &gix::Repository, branch: &str, path: &str) -> Result<Option<&'static str>, GitError> {
    let Some(commit) = super::engine::resolve_commit(repo, &format!("refs/heads/{branch}"))? else {
        return Ok(None);
    };

    match browse::lookup(repo, commit, path)? {
        browse::Lookup::Directory(_) => Ok(Some("directory")),
        browse::Lookup::File(file) => Ok(Some(file.mode)),
        browse::Lookup::Missing => Ok(None),
    }
}

/// Whether the entry at `path` on `branch` is a symlink; the editor must never follow one.
pub fn is_symlink(repo: &gix::Repository, branch: &str, path: &str) -> Result<bool, GitError> {
    Ok(entry_kind(repo, branch, path)? == Some("symlink"))
}

/// Whether `path` is tracked as a regular file on `branch`.
pub fn is_file(repo: &gix::Repository, branch: &str, path: &str) -> Result<bool, GitError> {
    Ok(entry_kind(repo, branch, path)? == Some("file"))
}

/// Rejects paths that normalize away or escape the tree. Returns the normalized path.
pub fn checked_path(path: &str) -> Result<String, GitError> {
    let Some(path) = browse::normalize_path(path) else {
        return Err(GitError::invalid("that isn't a valid file path"));
    };
    if path.is_empty() {
        return Err(GitError::invalid("a file path is required"));
    }

    Ok(path)
}

/// Validates one path segment (a file or directory name).
pub fn checked_segment(name: &str) -> Result<&str, GitError> {
    let name = name.trim();
    if name.is_empty()
        || name.len() > 255
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
        || name.contains('\n')
    {
        return Err(GitError::invalid("that isn't a valid file name"));
    }

    Ok(name)
}

/// Builds the repository path of a new file from its directory and the name typed in the
/// editor. The name may contain `/` to create intermediate directories; every segment is checked.
pub fn new_file_path(directory: &str, name: &str) -> Result<String, GitError> {
    let directory =
        browse::normalize_path(directory).ok_or_else(|| GitError::invalid("that isn't a valid directory"))?;
    let name = name.trim();
    if name.is_empty() {
        return Err(GitError::invalid("a file name is required"));
    }
    let mut segments = Vec::new();
    if !directory.is_empty() {
        segments.push(directory);
    }
    for segment in name.split('/') {
        checked_segment(segment)?;
        segments.push(segment.trim().to_owned());
    }
    let path = segments.join("/");
    if path.len() > 4096 {
        return Err(GitError::invalid("that file path is too long"));
    }

    Ok(path)
}

/// A directory and a single child name, joined into a checked repository path.
pub fn join_path(directory: &str, name: &str) -> Result<String, GitError> {
    new_file_path(directory, checked_segment(name)?)
}

/// The text bytes at `path` on `branch`, refusing binary or oversized blobs.
pub fn read_text(repo: &gix::Repository, branch: &str, path: &str) -> Result<Option<Vec<u8>>, GitError> {
    let Some(commit) = super::engine::resolve_commit(repo, &format!("refs/heads/{branch}"))? else {
        return Ok(None);
    };

    match browse::lookup(repo, commit, path)? {
        browse::Lookup::File(file) if file.mode == "file" && !file.binary && !file.truncated => {
            Ok(Some(file.content.into_bytes()))
        }
        _ => Ok(None),
    }
}
