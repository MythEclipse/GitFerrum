use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// A tag of the container registry pointing at a manifest digest.
#[model]
pub struct ContainerTag {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub digest: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}
