use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use rand::Rng;

use crate::mail::PasswordReset;
use crate::models::{PasswordResetToken, User};

const TOKEN_LIFETIME_MINUTES: i64 = 60;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[validate(required, email)]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required, max_length(128))]
    pub token: String,
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

/// The sha256 hex of a reset token, the only form kept in the database.
pub fn hash_token(token: &str) -> String {
    use sha2::{Digest, Sha256};

    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);

    hex::encode(bytes)
}

fn absolute_url(request: &Request, path: &str) -> String {
    let scheme = request.header("x-forwarded-proto").unwrap_or("http").to_owned();
    let host = request.header("host").unwrap_or("localhost").to_owned();

    format!("{scheme}://{host}{path}")
}

/// `GET /forgot-password`
pub async fn show_forgot() -> laravel::Result<Page> {
    Ok(inertia::render("Auth/ForgotPassword", props! {}))
}

/// `POST /forgot-password`: emails a reset link when the address belongs to an account. The
/// response is the same whether or not the address exists.
pub async fn send_link(request: Request) -> laravel::Result<Redirect> {
    let form: ForgotPassword = request.validate().await?;
    let Some(user) = User::first_where(User::email.eq(form.email.to_lowercase())).await? else {
        return Ok(Redirect::back().with(
            "status",
            "If an account exists for that address, a reset link is on its way.",
        ));
    };
    for old in PasswordResetToken::query()
        .filter(PasswordResetToken::user_id.eq(user.id))
        .get()
        .await?
    {
        old.delete().await?;
    }
    let token = new_token();
    let expires_at: laravel::time::Timestamp = laravel::now().plus(TOKEN_LIFETIME_MINUTES.minutes()).into();
    create!(PasswordResetToken {
        user: &user,
        token_hash: hash_token(&token).as_str(),
        expires_at: expires_at,
    })
    .await?;
    let url = absolute_url(&request, &format!("/reset-password/{token}"));
    mail::to(&user).send(PasswordReset { user, url }).await?;

    Ok(Redirect::back().with(
        "status",
        "If an account exists for that address, a reset link is on its way.",
    ))
}

/// `GET /reset-password/{token}`
pub async fn show_reset(Params(token): Params<String>) -> laravel::Result<Page> {
    Ok(inertia::render("Auth/ResetPassword", props! { token }))
}

/// `POST /reset-password`: consumes a valid, unexpired reset token and stores the new password.
pub async fn reset(Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    let Some(user) = User::first_where(User::email.eq(form.email.to_lowercase())).await? else {
        invalid!(email => "This password reset link is invalid or has expired.");
    };
    let hash = hash_token(&form.token);
    let Some(row) = PasswordResetToken::first_where(PasswordResetToken::token_hash.eq(&hash)).await? else {
        invalid!(email => "This password reset link is invalid or has expired.");
    };
    let now: laravel::time::Timestamp = laravel::now().into();
    if row.user_id != user.id || row.expires_at < now {
        invalid!(email => "This password reset link is invalid or has expired.");
    }
    let mut user = user;
    update!(user {
        password: &form.password
    })
    .await?;
    for token_row in PasswordResetToken::query()
        .filter(PasswordResetToken::user_id.eq(user.id))
        .get()
        .await?
    {
        token_row.delete().await?;
    }

    Ok(Redirect::to("/login").with("status", "Password reset. Sign in with your new password."))
}
