use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Organization, OrganizationRole, User};

/// A pending invitation for an existing user to join an organization with a given role. The row
/// lives until the invitee accepts or declines it, or an organization owner revokes it.
#[model]
pub struct OrganizationInvitation {
    pub id: u64,
    pub organization_id: u64,
    pub user_id: u64,
    pub invited_by_id: u64,
    pub role: OrganizationRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub invited_by: BelongsTo<User>,
}
