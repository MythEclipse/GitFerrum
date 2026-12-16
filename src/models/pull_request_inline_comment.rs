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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub pull_request: BelongsTo<PullRequest>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PullRequestInlineComment {
    /// The comment author or anyone with write access may delete an inline comment.
    pub fn can_delete(&self, user: &User, can_write: bool) -> bool {
        self.user_id == user.id || can_write
    }
}
