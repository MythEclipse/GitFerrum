use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{IssueComment, Label, Milestone, Repository, User};

/// An issue's state. Only `open` and `closed` exist; re-opening sets the state back to `open`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum IssueState {
    Open,
    Closed,
}

/// An issue in a repository. `number` counts from 1 per repository, so issue references read
/// as `#1`, `#2`, and so on; `id` is the database key used for relationships.
#[model]
pub struct Issue {
    pub id: u64,
    pub repository_id: u64,
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub state: IssueState,
    pub author_id: u64,
    pub milestone_id: Option<u64>,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub author: BelongsTo<User>,
    #[belongs_to]
    pub milestone: BelongsTo<Option<Milestone>>,
    #[has_many]
    pub comments: HasMany<IssueComment>,
    #[belongs_to_many]
    pub labels: BelongsToMany<Label>,
    #[belongs_to_many]
    pub assignees: BelongsToMany<User>,
}

impl Issue {
    pub fn is_open(&self) -> bool {
        self.state == IssueState::Open
    }

    /// The next per-repository issue number. Callers insert straight away; the unique index on
    /// `(repository_id, number)` turns a lost race into an error instead of a duplicate number.
    pub async fn next_number(repository_id: u64) -> laravel::Result<i64> {
        let highest: Option<i64> = Issue::query()
            .filter(Issue::repository_id.eq(repository_id))
            .order_by(Issue::number.desc())
            .value(Issue::number)
            .await?;

        Ok(highest.unwrap_or(0) + 1)
    }

    /// The author, or anyone with write access, may change the issue's title, body, labels,
    /// assignees, milestone, and state.
    pub fn can_edit(&self, user: &User, can_write: bool) -> bool {
        self.author_id == user.id || can_write
    }
}

#[factory(Issue)]
pub struct IssueFactory;

impl IssueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Issue> {
        create!(Issue {
            repository: Repository::factory(),
            number: fake.number(1..=1_000_000i64),
            title: fake.sentence(),
            body: Some(fake.paragraph()),
            state: IssueState::Open,
            author: User::factory(),
            closed_at: None,
        })
    }

    pub fn closed(self) -> Self {
        self.state(|issue, _| issue.state(IssueState::Closed).closed_at(laravel::now()))
    }
}
