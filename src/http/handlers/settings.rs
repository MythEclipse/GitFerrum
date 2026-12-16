use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    let two_factor_enabled = user.two_factor_confirmed_at.is_some() && user.two_factor_secret.is_some();
    let two_factor_pending = !two_factor_enabled && user.two_factor_secret.is_some();

    inertia::render(
        "Settings/Profile",
        props! { user, two_factor_enabled, two_factor_pending },
    )
}

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(1000))]
    pub bio: Option<String>,
    #[validate(max_length(500))]
    pub avatar_url: Option<String>,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(mut input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    input.avatar_url = match input.avatar_url.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(url) if url.starts_with("http://") || url.starts_with("https://") => Some(url.to_owned()),
        Some(_) => invalid!(avatar_url => "Enter an http or https URL."),
    };
    update!(user { ..input }).await?;

    Ok(Redirect::back().with("status", "Profile updated."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccountInput {
    #[validate(max_length(255))]
    pub password: Option<String>,
    #[validate(required, max_length(255))]
    pub confirmation: String,
}

/// `DELETE /settings/account`: permanently disables the account. The row is kept, anonymized,
/// so authored issues, pull requests and comments stay attributable to "Deleted user"; tokens,
/// SSH keys, memberships, stars, watches, follows, notifications and two-factor data are removed.
/// Users that still own repositories or are the last owner of an organization must hand them
/// over first.
pub async fn destroy_account(
    auth: laravel::auth::Auth<User>,
    Valid(input): Valid<DeleteAccountInput>,
) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        invalid!(email => "Unauthenticated.");
    };
    if input.confirmation.trim() != user.username {
        invalid!(confirmation => "Type your username to confirm.");
    }
    if let Some(hash) = &user.password {
        let password = input.password.as_deref().unwrap_or("");
        if password.is_empty() || !laravel::hash::check(password, hash).await {
            invalid!(password => "The password is incorrect.");
        }
    }
    if crate::models::Repository::query()
        .filter(crate::models::Repository::owner_id.eq(user.id))
        .exists()
        .await?
    {
        invalid!(confirmation => "Transfer or delete your repositories before deleting your account.");
    }
    for membership in crate::models::OrganizationMember::query()
        .filter(
            crate::models::OrganizationMember::user_id.eq(user.id)
                & crate::models::OrganizationMember::role.eq(crate::models::OrganizationRole::Owner),
        )
        .get()
        .await?
    {
        let other_owners = crate::models::OrganizationMember::query()
            .filter(
                crate::models::OrganizationMember::organization_id.eq(membership.organization_id)
                    & crate::models::OrganizationMember::role.eq(crate::models::OrganizationRole::Owner)
                    & crate::models::OrganizationMember::user_id.ne(user.id),
            )
            .exists()
            .await?;
        if !other_owners {
            invalid!(confirmation => "Transfer or delete your organizations before deleting your account.");
        }
    }

    for table in [
        "personal_access_tokens",
        "ssh_keys",
        "two_factor_recovery_codes",
        "email_verification_tokens",
        "password_reset_tokens",
        "notifications",
        "repository_collaborators",
        "repository_stars",
        "repository_watches",
        "issue_user",
        "pull_request_reviewers",
        "reactions",
        "organization_members",
        "team_members",
    ] {
        db::table(table).filter(col("user_id").eq(user.id)).delete().await?;
    }
    db::table("follows")
        .filter(col("follower_id").eq(user.id) | col("followed_id").eq(user.id))
        .delete()
        .await?;
    db::table("organization_invitations")
        .filter(col("user_id").eq(user.id) | col("invited_by_id").eq(user.id))
        .delete()
        .await?;

    let username = format!("deleted-user-{}", user.id);
    let email = format!("deleted-{}@deleted.invalid", user.id);
    let mut user = user;
    update!(user {
        username: username.as_str(),
        email: email.as_str(),
        name: "Deleted user",
        bio: None::<String>,
        avatar_url: None::<String>,
        password: None::<laravel::hash::PasswordHash>,
        provider: None::<laravel::auth::social::Provider>,
        provider_id: None::<String>,
        email_verified_at: None,
        two_factor_secret: None::<String>,
        two_factor_confirmed_at: None,
        is_admin: false,
        deleted_at: laravel::now(),
    })
    .await?;
    crate::audit::record(&user, "account.deleted", "Deleted their account").await?;
    auth.logout().await?;

    Ok(Redirect::to("/login").with("status", "Your account has been deleted."))
}
