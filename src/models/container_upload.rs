use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// An in-progress container blob upload; its bytes accumulate in a temporary file named by
/// `token` until the client finishes the upload with a digest.
#[model]
pub struct ContainerUpload {
    pub id: u64,
    pub repository_id: u64,
    pub token: String,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}
