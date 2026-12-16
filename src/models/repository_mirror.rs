use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// A pull mirror configuration: the local bare repository path a repository syncs its branches
/// and tags from when an administrator runs a sync.
#[model]
pub struct RepositoryMirror {
    pub id: u64,
    pub repository_id: u64,
    pub source_path: String,
    pub last_synced_at: Option<Timestamp>,
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}
