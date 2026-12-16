use std::collections::HashSet;

use laravel::model::create;

use crate::models::{
    Notification, NotificationKind, OrganizationMember, OrganizationRole, Owner, Repository, RepositoryWatch, User,
};

/// Records one notification per distinct recipient other than the actor who caused the event.
pub async fn send(
    repository: &Repository,
    actor: &User,
    recipients: impl IntoIterator<Item = User>,
    kind: NotificationKind,
    subject: &str,
    url: &str,
) -> laravel::Result<()> {
    let watchers: Vec<User> = RepositoryWatch::query()
        .filter(RepositoryWatch::repository_id.eq(repository.id))
        .with(RepositoryWatch::user)
        .get()
        .await?
        .into_iter()
        .filter_map(|watch| watch.user.try_loaded().cloned())
        .collect();
    let mut seen = HashSet::new();
    for recipient in recipients.into_iter().chain(watchers) {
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

/// Notifies the users mentioned as `@name` in `source` (except the actor). Mentions of accounts
/// that don't exist are ignored, and each mentioned user is notified once.
pub async fn send_mentions(
    repository: &Repository,
    actor: &User,
    source: &str,
    subject: &str,
    url: &str,
) -> laravel::Result<()> {
    let mut seen = HashSet::new();
    for name in crate::support::mentions::usernames(source) {
        if name == actor.username {
            continue;
        }
        let Some(user) = User::first_where(User::username.eq(&name)).await? else {
            continue;
        };
        if user.id == actor.id || !seen.insert(user.id) {
            continue;
        }
        create!(Notification {
            user: &user,
            actor: actor,
            repository: repository,
            kind: NotificationKind::Mention,
            subject: subject,
            url: url,
            read_at: None,
        })
        .await?;
    }

    Ok(())
}

/// The page path for an issue or pull request inside a repository.
/// The users to notify as the repository's owners: the user owner, or every owner of the owning
/// organization.
pub async fn owners(owner: &Owner) -> laravel::Result<Vec<User>> {
    match owner {
        Owner::User(user) => Ok(vec![user.clone()]),
        Owner::Organization(organization) => {
            let rows = OrganizationMember::query()
                .filter(
                    OrganizationMember::organization_id.eq(organization.id)
                        & OrganizationMember::role.eq(OrganizationRole::Owner),
                )
                .with(OrganizationMember::user)
                .get()
                .await?;
            Ok(rows
                .into_iter()
                .filter_map(|member| member.user.try_loaded().cloned())
                .collect())
        }
    }
}

pub fn path(owner: &Owner, repository: &Repository, section: &str, number: i64) -> String {
    format!("/{}/{}/{section}/{number}", owner.username(), repository.name)
}
