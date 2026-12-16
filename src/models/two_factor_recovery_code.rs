use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// One single-use two-factor recovery code: only the sha256 of the code is stored, with the
/// moment it was spent (if ever).
#[model]
pub struct TwoFactorRecoveryCode {
    pub id: u64,
    pub user_id: u64,
    pub code_hash: String,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
