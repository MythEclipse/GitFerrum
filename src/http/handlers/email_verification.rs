use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use rand::Rng;
use sha2::{Digest, Sha256};

use crate::mail::VerifyEmail;
use crate::models::{EmailVerificationToken, User};

const TOKEN_LIFETIME_HOURS: i64 = 24;

pub fn hash_token(token: &str) -> String {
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

/// `POST /email/verification-notification`: emails a fresh verification link to the signed-in
/// user's address (24 hour expiry, replacing any earlier token).
pub async fn send(request: Request) -> laravel::Result<Redirect> {
    let Some(user) = request.user::<User>().await? else {
        laravel::abort!(401);
    };
    if user.email_verified_at.is_some() {
        return Ok(Redirect::back().with("status", "Email is already verified."));
    }
    for old in EmailVerificationToken::query()
        .filter(EmailVerificationToken::user_id.eq(user.id))
        .get()
        .await?
    {
        old.delete().await?;
    }
    let token = new_token();
    let expires_at: laravel::time::Timestamp = laravel::now().plus(TOKEN_LIFETIME_HOURS.hours()).into();
    create!(EmailVerificationToken {
        user: &user,
        token_hash: hash_token(&token).as_str(),
        expires_at: expires_at,
    })
    .await?;
    let url = absolute_url(&request, &format!("/email/verify/{token}"));
    mail::to(&user).send(VerifyEmail { user, url }).await?;

    Ok(Redirect::back().with("status", "Verification link sent."))
}

/// `GET /email/verify/{token}`: confirms the address of the token's user and consumes every
/// verification token of that user.
pub async fn verify(Params(token): Params<String>, request: Request) -> laravel::Result<Redirect> {
    let invalid = || Redirect::to("/login").with("status", "This verification link is invalid or has expired.");
    let hash = hash_token(&token);
    let Some(row) = EmailVerificationToken::first_where(EmailVerificationToken::token_hash.eq(&hash)).await? else {
        return Ok(invalid());
    };
    let now: laravel::time::Timestamp = laravel::now().into();
    if row.expires_at < now {
        row.delete().await?;
        return Ok(invalid());
    }
    let Some(mut user) = User::first_where(User::id.eq(row.user_id)).await? else {
        return Ok(invalid());
    };
    if user.email_verified_at.is_none() {
        update!(user {
            email_verified_at: Some(now)
        })
        .await?;
    }
    for token_row in EmailVerificationToken::query()
        .filter(EmailVerificationToken::user_id.eq(user.id))
        .get()
        .await?
    {
        token_row.delete().await?;
    }
    if request.user::<User>().await?.is_some() {
        Ok(Redirect::to("/dashboard").with("status", "Email verified."))
    } else {
        Ok(Redirect::to("/login").with("status", "Email verified. You can sign in now."))
    }
}
