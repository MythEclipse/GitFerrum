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
