use std::collections::HashSet;

use laravel::model::create;

use crate::models::{Notification, NotificationKind, Repository, User};

/// Records one notification per distinct recipient other than the actor who caused the event.
pub async fn send(
    repository: &Repository,
    actor: &User,
    recipients: impl IntoIterator<Item = User>,
    kind: NotificationKind,
    subject: &str,
    url: &str,
) -> laravel::Result<()> {
    let mut seen = HashSet::new();
    for recipient in recipients {
        if recipient.id == actor.id || !seen.insert(recipient.id) {
            continue;
        }
        create!(Notification {
            user: &recipient,
            actor: actor,
            repository: repository,
            kind: kind,
            subject: subject,
            url: url,
            read_at: None,
        })
        .await?;
    }

    Ok(())
}

/// The page path for an issue or pull request inside a repository.
pub fn path(owner: &User, repository: &Repository, section: &str, number: i64) -> String {
    format!("/{}/{}/{section}/{number}", owner.username, repository.name)
}
