use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// One user starring one repository.
#[model]
pub struct RepositoryStar {
    pub id: u64,
    pub user_id: u64,
    pub repository_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}
