use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{PullRequest, User};

/// A user asked to review a pull request. The row is removed once that user submits a review.
#[model]
pub struct PullRequestReviewer {
    pub id: u64,
    pub pull_request_id: u64,
    pub user_id: u64,
    pub requested_by_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub pull_request: BelongsTo<PullRequest>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub requested_by: BelongsTo<User>,
}
