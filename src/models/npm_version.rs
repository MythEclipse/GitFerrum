use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// One published version of an npm package: the version metadata from `npm publish`, the tarball
/// filename, size, sha1 shasum, sha512 integrity and the sha256 key of the stored tarball.
#[model]
pub struct NpmVersion {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub version: String,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub shasum: String,
    pub integrity: String,
    pub metadata: String,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}
