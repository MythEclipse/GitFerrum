use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{DiscussionReply, Repository, User};

/// A repository discussion thread. `number` counts from 1 per repository so discussions read as
/// `#1`, `#2`, and so on; `id` is the database key used for relationships.
#[model]
pub struct Discussion {
    pub id: u64,
    pub repository_id: u64,
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub author_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub author: BelongsTo<User>,
    #[has_many]
    pub replies: HasMany<DiscussionReply>,
}

impl Discussion {
    pub async fn next_number(repository_id: u64) -> laravel::Result<i64> {
        let highest: Option<i64> = Discussion::query()
            .filter(Discussion::repository_id.eq(repository_id))
            .order_by(Discussion::number.desc())
            .value(Discussion::number)
            .await?;

        Ok(highest.unwrap_or(0) + 1)
    }

    /// The author, or anyone with write access, may change the title and body.
    pub fn can_edit(&self, user: &User, can_write: bool) -> bool {
        self.author_id == user.id || can_write
    }
}
