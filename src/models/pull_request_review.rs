use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{PullRequest, User};

/// What a reviewer concluded: approve the pull request, or ask for changes before it can merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    Approved,
    ChangesRequested,
}

/// One reviewer's verdict on a pull request. A user has at most one row per pull request;
/// submitting again replaces it, and dismissing clears it while keeping the history.
#[model]
pub struct PullRequestReview {
    pub id: u64,
    pub pull_request_id: u64,
    pub user_id: u64,
    pub state: ReviewState,
    pub body: Option<String>,
    pub dismissed_at: Option<Timestamp>,
    pub dismissed_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub pull_request: BelongsTo<PullRequest>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub dismissed_by: BelongsTo<Option<User>>,
}

impl PullRequestReview {
    pub fn is_active(&self) -> bool {
        self.dismissed_at.is_none()
    }

    /// Dismissing needs write access and applies to someone else's standing review.
    pub fn can_dismiss(&self, viewer: &User, can_write: bool) -> bool {
        can_write && self.is_active() && self.user_id != viewer.id
    }
}

#[factory(PullRequestReview)]
pub struct PullRequestReviewFactory;

impl PullRequestReviewFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PullRequestReview> {
        create!(PullRequestReview {
            pull_request: PullRequest::factory(),
            user: User::factory(),
            state: ReviewState::Approved,
            body: Some(fake.sentence()),
            dismissed_at: None,
        })
    }
}
