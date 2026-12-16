use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// One emoji reaction from a user to an issue, comment, pull request or pull request comment.
#[model]
pub struct Reaction {
    pub id: u64,
    pub user_id: u64,
    /// One of `reactions::TARGETS`: issue, issue_comment, pull_request, pull_request_comment.
    pub target_type: String,
    pub target_id: u64,
    /// One of `reactions::REACTIONS`.
    pub reaction: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
