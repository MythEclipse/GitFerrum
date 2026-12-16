use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Repository, User};

/// The event a notification describes; the page turns it into a sentence with the actor and
/// the subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    IssueOpened,
    IssueCommented,
    IssueClosed,
    PullRequestOpened,
    PullRequestCommented,
    PullRequestReviewed,
    PullRequestMerged,
    PullRequestClosed,
    Mention,
    ReviewRequested,
    ReleasePublished,
}

/// One event for one user. `url` is the repository-relative page to open from the list;
/// `subject` is the issue or pull request title.
#[model]
pub struct Notification {
    pub id: u64,
    pub user_id: u64,
    pub actor_id: u64,
    pub repository_id: u64,
    pub kind: NotificationKind,
    pub subject: String,
    pub url: String,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub actor: BelongsTo<User>,
    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}

impl Notification {
    pub fn is_unread(&self) -> bool {
        self.read_at.is_none()
    }
}

#[factory(Notification)]
pub struct NotificationFactory;

impl NotificationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Notification> {
        create!(Notification {
            user: User::factory(),
            actor: User::factory(),
            repository: Repository::factory(),
            kind: NotificationKind::IssueOpened,
            subject: fake.sentence(),
            url: "/demo/forge/issues/1",
            read_at: None,
        })
    }
}
