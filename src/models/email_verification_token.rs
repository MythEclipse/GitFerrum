use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// A single-use email verification token: only the sha256 of the emailed token is stored,
/// together with the moment it stops being valid.
#[model]
pub struct EmailVerificationToken {
    pub id: u64,
    pub user_id: u64,
    pub token_hash: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
