use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// A published (or drafted) release: notes attached to a tag in the repository.
#[model]
pub struct Release {
    pub id: u64,
    pub repository_id: u64,
    pub tag_name: String,
    pub name: String,
    pub body: Option<String>,
    pub author_id: u64,
    pub prerelease: bool,
    pub draft: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub author: BelongsTo<User>,
}

impl Release {
    /// Drafts are invisible to everyone without write access.
    pub fn visible_to(&self, can_write: bool) -> bool {
        !self.draft || can_write
    }

    pub fn can_edit(&self, user: &User, can_write: bool) -> bool {
        self.author_id == user.id || can_write
    }
}

#[factory(Release)]
pub struct ReleaseFactory;

impl ReleaseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Release> {
        let published_at: Timestamp = laravel::now().into();
        create!(Release {
            repository: Repository::factory(),
            tag_name: "v1.0.0",
            name: fake.sentence(),
            body: Some(fake.paragraph()),
            author: User::factory(),
            prerelease: false,
            draft: false,
            published_at: Some(published_at),
        })
    }
}
