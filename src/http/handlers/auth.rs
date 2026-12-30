use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use laravel::validation::invalid;

use crate::models::User;

pub(crate) const RESERVED_USERNAMES: &[&str] = &[
    "admin",
    "api",
    "dashboard",
    "explore",
    "login",
    "logout",
    "new",
    "register",
    "repositories",
    "settings",
    "up",
    "users",
];

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    let mut social_providers = Vec::new();
    for (variable, name) in [("GITHUB_CLIENT_ID", "github"), ("GOOGLE_CLIENT_ID", "google")] {
        if std::env::var(variable).is_ok_and(|value| !value.trim().is_empty()) {
            social_providers.push(name);
        }
    }

    inertia::render("Auth/Login", props! { social_providers })
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

pub async fn login(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip_network());

    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;

        invalid!(email => "These credentials do not match our records.");
    };

    if user.is_deleted() {
        invalid!(email => "These credentials do not match our records.");
    }
    if user.is_suspended() {
        invalid!(email => "This account has been suspended.");
    }

    if user.two_factor_confirmed_at.is_some() && user.two_factor_secret.is_some() {
        let session = login.request().session()?;
        session.put("two_factor_user_id", user.id);
        session.put("two_factor_remember", login.remember);
        rate_limit::clear(&key).await?;

        return Ok(Redirect::to("/two-factor-challenge"));
    }
    auth.login(&user).remember(login.remember).await?;
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(super::dashboard::show, ()))
}

pub async fn show_register() -> laravel::Result<Response> {
    if !crate::settings::get_bool(crate::settings::REGISTRATION_ENABLED, true).await? {
        return Ok(Redirect::to("/login")
            .with("status", "Registration is closed.")
            .into_response());
    }

    Ok(inertia::render("Auth/Register", ()).into_response())
}

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required,
        min_length(3),
        max_length(39),
        regex(r"\A[a-z0-9][a-z0-9_-]*\z"),
        unique(User::username)
    )]
    pub username: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn register(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    if !crate::settings::get_bool(crate::settings::REGISTRATION_ENABLED, true).await? {
        invalid!(email => "Registration is closed.");
    }
    if RESERVED_USERNAMES.contains(&form.username.as_str()) {
        invalid!(username => "That username is reserved.");
    }
    if crate::models::Organization::query()
        .filter(crate::models::Organization::slug.eq(&form.username))
        .exists()
        .await?
    {
        invalid!(username => "That username belongs to an organization.");
    }

    let user = create!(User {
        name: &form.name,
        username: &form.username,
        email: &form.email,
        password: form.password.as_str(),
        email_verified_at: None,
        is_admin: false,
        bio: None,
        suspended_at: None,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(super::dashboard::show))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}
