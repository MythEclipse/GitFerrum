use laravel::model::create;

use crate::models::{AuditLog, User};

/// Records an administrative or sensitive action for the audit trail.
pub async fn record(actor: &User, action: &str, summary: impl Into<String>) -> laravel::Result<()> {
    create!(AuditLog {
        actor: actor,
        action: action,
        summary: summary.into(),
    })
    .await?;

    Ok(())
}
