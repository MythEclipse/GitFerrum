use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{PullRequest, User};

/// A review comment anchored to a changed line of a pull request's diff: `path` is the file and
/// `line` is the line number on the new (source) side.
#[model]
pub struct PullRequestInlineComment {
    pub id: u64,
    pub pull_request_id: u64,
    pub user_id: u64,
    pub path: String,
    pub line: i64,
    pub body: String,
    pub resolved_at: Option<Timestamp>,
    pub resolved_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub pull_request: BelongsTo<PullRequest>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub resolved_by: BelongsTo<Option<User>>,
}

impl PullRequestInlineComment {
    /// The comment author or anyone with write access may delete an inline comment.
    pub fn can_delete(&self, user: &User, can_write: bool) -> bool {
        self.user_id == user.id || can_write
    }

    /// Anyone with write access or the pull request author may resolve or reopen a thread.
    pub fn can_resolve(&self, user: &User, can_write: bool, pull_request_author_id: u64) -> bool {
        can_write || user.id == pull_request_author_id
    }

    pub fn is_resolved(&self) -> bool {
        self.resolved_at.is_some()
    }
}
