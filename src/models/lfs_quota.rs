use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// A repository's Git LFS storage limit in bytes. A repository without a row is unlimited.
#[model]
pub struct LfsQuota {
    pub id: u64,
    pub repository_id: u64,
    pub quota_bytes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}
