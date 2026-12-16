use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// One published version of a Cargo crate: the index metadata from `cargo publish`, the sha256
/// checksum and size of the `.crate` file (stored under the registry directory by checksum).
#[model]
pub struct CrateVersion {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub version: String,
    pub checksum: String,
    pub metadata: String,
    pub size_bytes: u64,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}
