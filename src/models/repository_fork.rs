use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// Marks `repository` as a fork of `source_repository` (kept nullable so deleting the source
/// leaves the fork in place, just detached).
#[model]
pub struct RepositoryFork {
    pub id: u64,
    pub repository_id: u64,
    pub source_repository_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub source_repository: BelongsTo<Option<Repository>>,
}
