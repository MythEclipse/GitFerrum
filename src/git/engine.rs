use std::path::Path;

use gix::hash::ObjectId;

use super::error::GitError;
use super::storage;

/// Creates an empty bare repository at the storage path derived from the database ids. The
/// default branch is `main` (gix's default), which the database row records as the default
/// branch.
pub fn init_bare(root: &Path, owner_id: u64, repository_id: u64) -> Result<(), GitError> {
    let path = storage::repository_path(root, owner_id, repository_id);
    if path.exists() {
        return Err(GitError::invalid("the repository storage already exists"));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let repo = gix::init_bare(&path)?;
    // `gix::init_bare` follows the host's `init.defaultBranch`; a new GitFerrum repository always
    // starts out on `main`, which is what the database row records.
    set_head(&repo, "main")?;

    Ok(())
}

/// Moves a repository's bare directory into another owner's namespace (ownership transfer).
pub fn move_repository(root: &Path, from_owner: u64, repository_id: u64, to_owner: u64) -> Result<(), GitError> {
    let from = storage::repository_path(root, from_owner, repository_id);
    let to = storage::repository_path(root, to_owner, repository_id);
    if !from.is_dir() {
        return Err(GitError::NotFound);
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if to.exists() {
        return Err(GitError::invalid("the destination storage already exists"));
    }
    std::fs::rename(&from, &to)?;

    Ok(())
}

/// Copies a repository's bare directory to a new repository's storage (forking).
pub fn copy_repository(root: &Path, from_owner: u64, from_id: u64, to_owner: u64, to_id: u64) -> Result<(), GitError> {
    let from = storage::repository_path(root, from_owner, from_id);
    let to = storage::repository_path(root, to_owner, to_id);
    if !from.is_dir() {
        return Err(GitError::NotFound);
    }
    copy_directory(&from, &to)?;

    Ok(())
}

fn copy_directory(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let destination = to.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_directory(&entry.path(), &destination)?;
        } else if file_type.is_file() {
            std::fs::copy(entry.path(), &destination)?;
        }
    }

    Ok(())
}

/// Opens a repository's bare Git directory.
pub fn open(root: &Path, owner_id: u64, repository_id: u64) -> Result<gix::Repository, GitError> {
    let path = storage::repository_path(root, owner_id, repository_id);
    if !path.is_dir() {
        return Err(GitError::NotFound);
    }

    Ok(gix::open(path)?)
}

/// Removes a repository's bare Git directory.
pub fn remove(root: &Path, owner_id: u64, repository_id: u64) -> Result<(), GitError> {
    let path = storage::repository_path(root, owner_id, repository_id);
    if path.is_dir() {
        std::fs::remove_dir_all(path)?;
    }

    Ok(())
}

/// One reference as the web UI and the Git advertisement see it.
#[derive(Clone, Debug)]
pub struct RefInfo {
    /// The full name, such as `refs/heads/main`.
    pub name: String,
    /// The name without its `refs/heads/` or `refs/tags/` prefix.
    pub short_name: String,
    /// The object the reference points to.
    pub target: ObjectId,
    /// The non-tag object an annotated tag eventually points to.
    pub peeled: Option<ObjectId>,
}

pub const BRANCH_PREFIX: &str = "refs/heads/";
pub const TAG_PREFIX: &str = "refs/tags/";

/// Lists the references under `prefix`, sorted by full name. Annotated tags carry the object
/// they peel to.
pub fn list_refs(repo: &gix::Repository, prefix: &str) -> Result<Vec<RefInfo>, GitError> {
    let mut refs = Vec::new();

    for reference in repo.references()?.all()? {
        let mut reference = reference?;
        let name = reference.name().as_bstr().to_string();
        if !name.starts_with(prefix) {
            continue;
        }
        let Some(id) = reference.try_id() else {
            continue;
        };
        let target = id.detach();
        let peeled = if prefix == TAG_PREFIX {
            let peeled = reference.peel_to_id()?.detach();
            (peeled != target).then_some(peeled)
        } else {
            None
        };

        refs.push(RefInfo {
            short_name: name[prefix.len()..].to_owned(),
            name,
            target,
            peeled,
        });
    }

    refs.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(refs)
}

pub fn branches(repo: &gix::Repository) -> Result<Vec<RefInfo>, GitError> {
    list_refs(repo, BRANCH_PREFIX)
}

pub fn tags(repo: &gix::Repository) -> Result<Vec<RefInfo>, GitError> {
    list_refs(repo, TAG_PREFIX)
}

/// Resolves a branch name, tag name, or object id to the object it names.
pub fn resolve(repo: &gix::Repository, revision: &str) -> Result<Option<ObjectId>, GitError> {
    if revision.is_empty()
        || revision.len() > 255
        || revision.contains("..")
        || revision.starts_with('/')
        || revision.contains('\0')
    {
        return Ok(None);
    }

    match repo.rev_parse_single(revision) {
        Ok(id) => Ok(Some(id.detach())),
        Err(_) => Ok(None),
    }
}

/// The branch name a revision refers to: a branch, or a tag that peels to a commit.
pub fn resolve_commit(repo: &gix::Repository, revision: &str) -> Result<Option<ObjectId>, GitError> {
    let Some(id) = resolve(repo, revision)? else {
        return Ok(None);
    };

    match repo.find_object(id)?.peel_to_commit() {
        Ok(commit) => Ok(Some(commit.id)),
        Err(_) => Ok(None),
    }
}

/// Points `HEAD` at the given local branch, like `git symbolic-ref HEAD refs/heads/<branch>`.
pub fn set_head(repo: &gix::Repository, branch: &str) -> Result<(), GitError> {
    use gix::refs::Target;
    use gix::refs::transaction::{PreviousValue, RefEdit};

    let target = gix::refs::FullName::try_from(format!("refs/heads/{branch}"))
        .map_err(|_| GitError::invalid("invalid branch name"))?;
    let head = gix::refs::FullName::try_from("HEAD").map_err(|_| GitError::invalid("invalid reference name"))?;

    repo.edit_reference(RefEdit::update(
        head,
        Target::Symbolic(target),
        PreviousValue::Any,
        "set default branch",
    ))?;

    Ok(())
}

/// The full id of the object a commit id or tag id points to after peeling tags.
pub fn peel_to_object(repo: &gix::Repository, id: ObjectId) -> Result<Option<ObjectId>, GitError> {
    match repo.find_object(id)?.peel_tags_to_end() {
        Ok(object) => Ok(Some(object.id)),
        Err(_) => Ok(None),
    }
}
