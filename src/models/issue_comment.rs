use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Issue, User};

/// A comment on an issue.
#[model]
pub struct IssueComment {
    pub id: u64,
    pub issue_id: u64,
    pub user_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub issue: BelongsTo<Issue>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl IssueComment {
    /// The author, or an admin or write-level repository user, may delete a comment.
    pub fn can_delete(&self, user: &User, can_write: bool) -> bool {
        self.user_id == user.id || can_write
    }
}

#[factory(IssueComment)]
pub struct IssueCommentFactory;

impl IssueCommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<IssueComment> {
        create!(IssueComment {
            issue: Issue::factory(),
            user: User::factory(),
            body: fake.sentence(),
        })
    }
}
