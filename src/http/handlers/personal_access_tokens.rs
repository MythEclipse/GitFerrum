use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{PersonalAccessToken, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens = PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .order_by(PersonalAccessToken::created_at.desc())
        .order_by(PersonalAccessToken::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Settings/Tokens", props! { tokens }))
}

#[laravel::input(fills = PersonalAccessToken)]
#[validate(authenticated)]
pub struct StoreToken {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreToken>,
) -> laravel::Result<Redirect> {
    let generated = PersonalAccessToken::generate();

    create!(PersonalAccessToken {
        user: &user,
        name: &form.name,
        token_hash: generated.hash,
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    // The plaintext token is shown once, through the flash message, and never stored.
    Ok(Redirect::back().with(
        "status",
        format!(
            "New token (copy it now, it won't be shown again): {}",
            generated.plaintext
        ),
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    personal_access_token: PersonalAccessToken,
) -> laravel::Result<Redirect> {
    if personal_access_token.user_id != user.id {
        laravel::abort!(404);
    }

    personal_access_token.delete().await?;

    Ok(Redirect::back().with("status", "Token revoked."))
}
