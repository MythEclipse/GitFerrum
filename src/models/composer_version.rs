use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// One published version of a Composer package: the metadata JSON from the publish request, the
/// dist zip filename, size, sha1 shasum and the sha256 key of the stored zip bytes.
#[model]
pub struct ComposerVersion {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub version: String,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub shasum: String,
    pub metadata: String,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}
