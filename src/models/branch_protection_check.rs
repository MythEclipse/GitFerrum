use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::BranchProtection;

/// One required commit status context for a branch protection rule.
#[model]
pub struct BranchProtectionCheck {
    pub id: u64,
    pub branch_protection_id: u64,
    pub context: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub branch_protection: BelongsTo<BranchProtection>,
}
