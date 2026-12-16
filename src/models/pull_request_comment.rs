use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{PullRequest, User};

/// A general discussion comment on a pull request.
#[model]
pub struct PullRequestComment {
    pub id: u64,
    pub pull_request_id: u64,
    pub user_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub pull_request: BelongsTo<PullRequest>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PullRequestComment {
    /// The author, or an admin or write-level repository user, may delete a comment.
    pub fn can_delete(&self, user: &User, can_write: bool) -> bool {
        self.user_id == user.id || can_write
    }
}

#[factory(PullRequestComment)]
pub struct PullRequestCommentFactory;

impl PullRequestCommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PullRequestComment> {
        create!(PullRequestComment {
            pull_request: PullRequest::factory(),
            user: User::factory(),
            body: fake.sentence(),
        })
    }
}
