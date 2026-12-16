use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// One manifest of the container registry, stored under its own `sha256:<hex>` digest with its
/// media type.
#[model]
pub struct ContainerManifest {
    pub id: u64,
    pub repository_id: u64,
    pub digest: String,
    pub media_type: String,
    pub size_bytes: u64,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}
