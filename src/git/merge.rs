use gix::actor::Signature;
use gix::hash::ObjectId;
use gix::merge::blob::builtin_driver::text::Labels;
use gix::merge::tree::TreatAsUnresolved;
use gix::refs::transaction::{PreviousValue, RefEdit};
use gix::refs::{FullName, Target};

use super::browse::{self, CommitInfo};
use super::engine;
use super::error::GitError;

/// What merging source into target would do right now, as shown on a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mergeability {
    /// The target branch is an ancestor of the source branch, so it can just move forward.
    FastForward,
    /// The branches diverged and merge without conflicts; a merge commit is needed.
    Clean,
    /// The target already contains every change in the source.
    UpToDate,
    /// The histories share no commit.
    Unrelated,
    /// The merge would conflict, listed by path.
    Conflicting(Vec<String>),
}

impl Mergeability {
    /// The short status the pull request page shows.
    pub fn label(&self) -> &'static str {
        match self {
            Self::FastForward => "fast-forward",
            Self::Clean => "mergeable",
            Self::UpToDate => "up to date",
            Self::Unrelated => "unrelated histories",
            Self::Conflicting(_) => "conflicting",
        }
    }

    pub fn conflict_paths(&self) -> &[String] {
        match self {
            Self::Conflicting(paths) => paths,
            _ => &[],
        }
    }
}

/// How the merge commit is built when the target can't simply move forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeStrategy {
    /// A merge commit with the target and the source as parents.
    Merge,
    /// One new commit on the target carrying the source's tree.
    Squash,
}

impl MergeStrategy {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "merge" => Some(Self::Merge),
            "squash" => Some(Self::Squash),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MergeOutcome {
    /// What the target branch points at afterwards.
    pub commit: ObjectId,
    /// True when the target simply moved forward to the source commit.
    pub fast_forward: bool,
}

/// The commit a local branch points at, or an error when the branch doesn't exist.
pub fn branch_head(repo: &gix::Repository, branch: &str) -> Result<ObjectId, GitError> {
    engine::resolve_commit(repo, &format!("refs/heads/{branch}"))?
        .ok_or_else(|| GitError::invalid(format!("branch `{branch}` doesn't exist")))
}

/// Reports whether `source` can merge into `target` right now without changing anything.
pub fn mergeability(
    repo: &gix::Repository,
    source: &str,
    target: &str,
) -> Result<Mergeability, GitError> {
    let source_id = branch_head(repo, source)?;
    let target_id = branch_head(repo, target)?;
    if source_id == target_id {
        return Ok(Mergeability::UpToDate);
    }

    let base = repo.merge_base(target_id, source_id)?.map(|id| id.detach());
    match base {
        Some(base) if base == target_id => return Ok(Mergeability::FastForward),
        Some(base) if base == source_id => return Ok(Mergeability::UpToDate),
        None => return Ok(Mergeability::Unrelated),
        Some(_) => {}
    }

    let outcome = merge_trees(repo, target_id, source_id)?;
    if outcome.has_unresolved_conflicts(TreatAsUnresolved::git()) {
        return Ok(Mergeability::Conflicting(conflict_paths(&outcome.conflicts)));
    }

    Ok(Mergeability::Clean)
}

/// Merges `source` into `target`, updating the target branch. The caller holds the repository
/// lock, so the heads read here are the heads the update is checked against.
pub fn merge(
    repo: &gix::Repository,
    source: &str,
    target: &str,
    strategy: MergeStrategy,
    actor: &Signature,
    message: &str,
) -> Result<MergeOutcome, GitError> {
    let source_id = branch_head(repo, source)?;
    let target_id = branch_head(repo, target)?;
    if source_id == target_id {
        return Err(GitError::invalid(format!(
            "`{source}` has nothing that `{target}` doesn't already have"
        )));
    }

    let base = repo.merge_base(target_id, source_id)?.map(|id| id.detach());
    let fast_forward =
        base == Some(target_id) && strategy == MergeStrategy::Merge;

    let new_commit = if fast_forward {
        source_id
    } else {
        let tree = if base == Some(target_id) {
            repo.find_commit(source_id)?.tree_id()?.detach()
        } else {
            let outcome = merge_trees(repo, target_id, source_id)?;
            if outcome.has_unresolved_conflicts(TreatAsUnresolved::git()) {
                return Err(GitError::conflict(conflict_paths(&outcome.conflicts)));
            }
            let mut editor = outcome.tree;
            editor.write()?.detach()
        };
        let parents: Vec<ObjectId> = match strategy {
            MergeStrategy::Merge => vec![target_id, source_id],
            MergeStrategy::Squash => vec![target_id],
        };
        let mut committer_buf = gix::date::parse::TimeBuf::default();
        let mut author_buf = gix::date::parse::TimeBuf::default();
        let committer = actor.to_ref(&mut committer_buf);
        let author = actor.to_ref(&mut author_buf);
        let commit = repo.new_commit_as(committer, author, message, tree, parents)?;

        commit.id
    };

    let name = FullName::try_from(format!("refs/heads/{target}"))
        .map_err(|_| GitError::invalid("invalid branch name"))?;
    let log = format!("merge {source} into {target}: {}", first_line(message));
    repo.edit_reference(RefEdit::update(
        name,
        Target::Object(new_commit),
        PreviousValue::MustExistAndMatch(Target::Object(target_id)),
        log,
    ))?;

    Ok(MergeOutcome {
        commit: new_commit,
        fast_forward,
    })
}

/// Commits reachable from `tip` that aren't reachable from `hidden`, newest first: the commits
/// a pull request adds.
pub fn commits_between(
    repo: &gix::Repository,
    tip: ObjectId,
    hidden: ObjectId,
) -> Result<Vec<CommitInfo>, GitError> {
    let walk = repo.rev_walk([tip]).with_hidden([hidden]).all()?;
    let mut commits = Vec::new();
    for info in walk {
        let info = info?;
        if let Some(commit) = browse::commit_info(repo, info.id)? {
            commits.push(commit);
        }
    }

    Ok(commits)
}

/// A commit signature for the user performing a merge or squash.
pub fn signature(name: &str, email: &str) -> Signature {
    Signature {
        name: name.into(),
        email: email.into(),
        time: gix::date::Time::now_utc(),
    }
}

fn merge_trees(
    repo: &gix::Repository,
    target_id: ObjectId,
    source_id: ObjectId,
) -> Result<gix::merge::tree::Outcome<'_>, GitError> {
    let options = repo.tree_merge_options()?;
    let outcome = repo.merge_commits(target_id, source_id, no_labels(), options.into())?;

    Ok(outcome.tree_merge)
}

fn no_labels<'a>() -> Labels<'a> {
    Labels {
        ancestor: None,
        current: None,
        other: None,
    }
}

fn conflict_paths(conflicts: &[gix::merge::tree::Conflict]) -> Vec<String> {
    let mut paths: Vec<String> = conflicts
        .iter()
        .flat_map(|conflict| {
            let (ours, theirs) = conflict.changes_in_resolution();
            [
                ours.location().to_string(),
                theirs.location().to_string(),
            ]
        })
        .filter(|path| !path.is_empty())
        .collect();
    paths.sort();
    paths.dedup();

    paths
}

fn first_line(message: &str) -> &str {
    message.lines().next().unwrap_or(message)
}
