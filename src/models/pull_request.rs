use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{PullRequestComment, PullRequestReview, Repository, User};

/// A pull request's state: open for review, closed without merging, or merged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum PullRequestState {
    Open,
    Closed,
    Merged,
}

/// A request to merge `source_branch` into `target_branch` in the same repository. Like issues,
/// `number` counts from 1 per repository.
#[model]
pub struct PullRequest {
    pub id: u64,
    pub repository_id: u64,
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub state: PullRequestState,
    pub author_id: u64,
    pub source_branch: String,
    pub target_branch: String,
    pub merge_commit: Option<String>,
    pub merged_at: Option<Timestamp>,
    pub merged_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub author: BelongsTo<User>,
    #[belongs_to]
    pub merged_by: BelongsTo<Option<User>>,
    #[has_many]
    pub comments: HasMany<PullRequestComment>,
    #[has_many]
    pub reviews: HasMany<PullRequestReview>,
}

impl PullRequest {
    pub fn is_open(&self) -> bool {
        self.state == PullRequestState::Open
    }

    /// The next per-repository pull request number. The unique index on
    /// `(repository_id, number)` turns a lost race into an error instead of a duplicate.
    pub async fn next_number(repository_id: u64) -> laravel::Result<i64> {
        let highest: Option<i64> = PullRequest::query()
            .filter(PullRequest::repository_id.eq(repository_id))
            .order_by(PullRequest::number.desc())
            .value(PullRequest::number)
            .await?;

        Ok(highest.unwrap_or(0) + 1)
    }

    /// The author, or anyone with write access, may edit the title, body, and state.
    pub fn can_edit(&self, user: &User, can_write: bool) -> bool {
        self.author_id == user.id || can_write
    }

    /// Only an author or writer may merge, and only an open request merges.
    pub fn can_merge(&self, user: &User, can_write: bool) -> bool {
        self.is_open() && self.can_edit(user, can_write)
    }
}

#[factory(PullRequest)]
pub struct PullRequestFactory;

impl PullRequestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PullRequest> {
        create!(PullRequest {
            repository: Repository::factory(),
            number: fake.number(1..=1_000_000i64),
            title: fake.sentence(),
            body: Some(fake.paragraph()),
            state: PullRequestState::Open,
            author: User::factory(),
            source_branch: "feature",
            target_branch: "main",
            merge_commit: None,
            merged_at: None,
        })
    }
}
