use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// One topic tag on a repository (`self-hosted`, `rust`, ...).
#[model]
pub struct RepositoryTopic {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}
