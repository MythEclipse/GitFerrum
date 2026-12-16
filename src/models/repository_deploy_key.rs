use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// An SSH key attached to one repository as a deploy key: it identifies the repository (not a
/// user) and is either read-only or allowed to write, depending on `can_write`.
#[model]
pub struct RepositoryDeployKey {
    pub id: u64,
    pub repository_id: u64,
    pub title: String,
    pub fingerprint: String,
    pub public_key: String,
    pub can_write: bool,
    pub created_by_id: Option<u64>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}
