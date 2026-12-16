use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// One content-addressed blob of the container registry (layer or config), named by its
/// `sha256:<hex>` digest.
#[model]
pub struct ContainerBlob {
    pub id: u64,
    pub repository_id: u64,
    pub digest: String,
    pub size_bytes: u64,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}
