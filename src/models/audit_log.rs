use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// One audited action: who did what, as a short action key (`user.suspended`,
/// `repository.transferred`, ...) and a human summary. `actor_id` is cleared when the acting
/// account is deleted; the row stays as history.
#[model]
pub struct AuditLog {
    pub id: u64,
    pub actor_id: Option<u64>,
    pub action: String,
    pub summary: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub actor: BelongsTo<Option<User>>,
}
