use laravel::auth::Auth;
use laravel::auth::social::{self as oauth, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::access::Access;
use crate::models::{Follow, RepositoryStar, RepositoryWatch, User};

/// `POST /{owner}/{repo}/star`: star a repository you can see.
pub async fn star(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let user = view.signed_in();
    let exists = RepositoryStar::query()
        .filter(RepositoryStar::user_id.eq(user.id) & RepositoryStar::repository_id.eq(view.repository.id))
        .exists()
        .await?;
    if !exists {
        create!(RepositoryStar {
            user: user,
            repository: &view.repository,
        })
        .await?;
    }

    Ok(Redirect::back())
}

/// `DELETE /{owner}/{repo}/star`: remove your star.
pub async fn unstar(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let rows = RepositoryStar::query()
        .filter(RepositoryStar::user_id.eq(view.signed_in().id) & RepositoryStar::repository_id.eq(view.repository.id))
        .get()
        .await?;
    for row in rows {
        row.delete().await?;
    }

    Ok(Redirect::back())
}

/// `POST /{owner}/{repo}/watch`: get notified about this repository's issues and pull requests.
pub async fn watch(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let user = view.signed_in();
    let exists = RepositoryWatch::query()
        .filter(RepositoryWatch::user_id.eq(user.id) & RepositoryWatch::repository_id.eq(view.repository.id))
        .exists()
        .await?;
    if !exists {
        create!(RepositoryWatch {
            user: user,
            repository: &view.repository,
        })
        .await?;
    }

    Ok(Redirect::back())
}

/// `DELETE /{owner}/{repo}/watch`: stop watching.
pub async fn unwatch(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let rows = RepositoryWatch::query()
        .filter(
            RepositoryWatch::user_id.eq(view.signed_in().id) & RepositoryWatch::repository_id.eq(view.repository.id),
        )
        .get()
        .await?;
    for row in rows {
        row.delete().await?;
    }

    Ok(Redirect::back())
}

/// `POST /users/{username}/follow`: follow another user.
pub async fn follow(
    Authenticated(user): Authenticated<User>,
    Params(username): Params<String>,
) -> laravel::Result<Redirect> {
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    if target.id == user.id {
        invalid!(follow => "You can't follow yourself.");
    }
    Follow::follow(user.id, target.id).await?;
    Ok(Redirect::back())
}

/// `DELETE /users/{username}/follow`: unfollow.
pub async fn unfollow(
    Authenticated(user): Authenticated<User>,
    Params(username): Params<String>,
) -> laravel::Result<Redirect> {
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    Follow::unfollow(user.id, target.id).await?;

    Ok(Redirect::back())
}

/// `GET /auth/{provider}/redirect`: sends the visitor to the provider's login page.
pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    oauth::redirect(provider)
}

/// `GET /auth/{provider}/callback`: verifies the provider response, finds or creates the local
/// account (linking by verified email when needed) and signs it in.
pub async fn callback(
    Params(provider): Params<Provider>,
    auth: Auth<User>,
    session: Session,
) -> laravel::Result<Redirect> {
    let profile = match oauth::user(provider).await {
        Ok(profile) => profile,
        Err(oauth::Error::Denied) => return Ok(Redirect::to("/login")),
        Err(error) => return Err(error.into()),
    };
    let user = match find_or_create(&profile).await? {
        Lookup::User(user) => user,
        Lookup::Unconfirmed => {
            return Ok(Redirect::to("/login").with("status", "We couldn't confirm your email address."));
        }
        Lookup::RegistrationClosed => {
            return Ok(Redirect::to("/login").with("status", "Registration is closed."));
        }
    };
    if user.is_deleted() {
        return Ok(Redirect::to("/login").with("status", "We couldn't confirm your email address."));
    }
    if user.is_suspended() {
        return Ok(Redirect::to("/login").with("status", "This account has been suspended."));
    }
    if user.two_factor_confirmed_at.is_some() && user.two_factor_secret.is_some() {
        session.put("two_factor_user_id", user.id);
        session.put("two_factor_remember", true);

        return Ok(Redirect::to("/two-factor-challenge"));
    }
    auth.login(&user).remember(true).await?;

    Ok(Redirect::intended(super::dashboard::show, ()))
}

/// What matching an external profile against the local accounts produced.
#[allow(clippy::large_enum_variant)]
enum Lookup {
    /// An existing account: linked by provider id, or by verified email.
    User(User),
    /// The provider did not assert a verified email address.
    Unconfirmed,
    /// No local account matches and registration is closed.
    RegistrationClosed,
}

async fn find_or_create(profile: &oauth::User) -> laravel::Result<Lookup> {
    if let Some(linked) =
        User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?
    {
        return Ok(Lookup::User(linked));
    }
    let Some(email) = profile.verified_email() else {
        return Ok(Lookup::Unconfirmed);
    };
    let email = email.to_owned();
    if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
        if user.email_verified_at.is_none() {
            update!(user {
                password: None::<laravel::hash::PasswordHash>,
                email_verified_at: laravel::now(),
            })
            .await?;
        }
        if user.provider.is_none() {
            update!(user {
                provider: Some(profile.provider.clone()),
                provider_id: Some(profile.id.clone()),
            })
            .await?;
        }

        return Ok(Lookup::User(user));
    }
    if !crate::settings::get_bool(crate::settings::REGISTRATION_ENABLED, true).await? {
        return Ok(Lookup::RegistrationClosed);
    }
    let username = unique_username(profile).await?;
    let user = create!(User {
        name: profile.name.clone().unwrap_or_else(|| email.clone()),
        username: username.as_str(),
        email: email.as_str(),
        email_verified_at: laravel::now(),
        password: None::<laravel::hash::PasswordHash>,
        provider: Some(profile.provider.clone()),
        provider_id: Some(profile.id.clone()),
        avatar_url: profile.avatar.as_deref(),
        is_admin: false,
        bio: None,
        suspended_at: None,
    })
    .await?;

    Ok(Lookup::User(user))
}

/// Derives an unused, valid username from the provider nickname (or name, or email local part).
async fn unique_username(profile: &oauth::User) -> laravel::Result<String> {
    let source = profile
        .nickname
        .clone()
        .or_else(|| profile.name.clone())
        .unwrap_or_else(|| profile.id.clone());
    let mut base: String = source
        .chars()
        .flat_map(char::to_lowercase)
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect();
    while base.ends_with('-') {
        base.pop();
    }
    base = base.trim_start_matches('-').chars().take(24).collect();
    if base.is_empty()
        || !base
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphanumeric())
    {
        base = format!("user{base}").trim_start_matches('-').to_owned();
    }
    let mut candidate = base.clone();
    let mut suffix = 1u32;
    loop {
        let taken = super::auth::RESERVED_USERNAMES.contains(&candidate.as_str())
            || !User::is_valid_username(&candidate)
            || User::query().filter(User::username.eq(&candidate)).exists().await?
            || crate::models::Organization::query()
                .filter(crate::models::Organization::slug.eq(&candidate))
                .exists()
                .await?;
        if !taken {
            return Ok(candidate);
        }
        candidate = format!("{base}-{suffix}");
        suffix += 1;
        if suffix > 9_999 {
            invalid!(username => "Could not derive a username.");
        }
    }
}
