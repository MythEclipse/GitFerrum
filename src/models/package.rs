use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User};

/// A named generic package in a repository; its uploaded files live in `package_versions`.
#[model]
pub struct Package {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[has_many]
    pub versions: HasMany<PackageVersion>,
}

/// One uploaded version of a package: the original filename, size, sha256 and the user who
/// uploaded it. The bytes live under the packages storage directory keyed by the sha256.
#[model]
pub struct PackageVersion {
    pub id: u64,
    pub package_id: u64,
    pub version: String,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub uploaded_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub package: BelongsTo<Package>,
    #[belongs_to]
    pub uploaded_by: BelongsTo<Option<User>>,
}
