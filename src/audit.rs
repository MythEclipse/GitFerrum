use laravel::model::create;

use crate::models::{AuditLog, User};

/// Records an administrative or sensitive action for the audit trail.
pub async fn record(actor: &User, action: &str, summary: impl Into<String>) -> laravel::Result<()> {
    create!(AuditLog {
        actor: actor,
        action,
        summary: summary.into(),
    })
    .await?;

    Ok(())
}

/// Records an action taken by the system itself (a scheduled task with no signed-in user); the
/// audit row has no actor and shows as `system` in the admin log.
pub async fn record_system(action: &str, summary: impl Into<String>) -> laravel::Result<()> {
    create!(AuditLog {
        actor_id: None,
        action,
        summary: summary.into(),
    })
    .await?;

    Ok(())
}
