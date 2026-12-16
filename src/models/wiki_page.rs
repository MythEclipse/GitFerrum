use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// One page of a repository's wiki. Pages are addressed by a slug derived from the title.
#[model]
pub struct WikiPage {
    pub id: u64,
    pub repository_id: u64,
    pub slug: String,
    pub title: String,
    pub body: Option<String>,
    pub author_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub author: BelongsTo<User>,
}
