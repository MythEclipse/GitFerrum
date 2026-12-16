use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// Metadata for one Git LFS object stored on disk under `storage/lfs/{repository_id}/`. `oid` is
/// the sha256 of the content as lowercase hex; `size` is its length in bytes.
#[model]
pub struct LfsObject {
    pub id: u64,
    pub repository_id: u64,
    pub oid: String,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}
