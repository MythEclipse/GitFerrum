use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Discussion, User};

/// One reply in a discussion thread.
#[model]
pub struct DiscussionReply {
    pub id: u64,
    pub discussion_id: u64,
    pub author_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub discussion: BelongsTo<Discussion>,
    #[belongs_to]
    pub author: BelongsTo<User>,
}

impl DiscussionReply {
    /// The reply author or anyone with write access may delete a reply.
    pub fn can_delete(&self, user: &User, can_write: bool) -> bool {
        self.author_id == user.id || can_write
    }
}
