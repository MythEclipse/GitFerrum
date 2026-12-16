use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{TwoFactorRecoveryCode, User};
use crate::two_factor;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmCode {
    #[validate(required, max_length(10))]
    pub code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DisableTwoFactor {
    #[validate(required, current_password)]
    pub current_password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct ChallengeCode {
    #[validate(required, max_length(64))]
    pub code: String,
}

/// `GET /settings/two-factor`: setup page. `pending_secret` is present after a secret was
/// generated but before a code confirmed it; `enabled` once confirmed.
pub async fn show(session: Session, Authenticated(user): Authenticated<User>) -> Page {
    let enabled = user.two_factor_confirmed_at.is_some() && user.two_factor_secret.is_some();
    let pending_secret = if enabled { None } else { user.two_factor_secret.clone() };
    let otpauth = pending_secret
        .as_deref()
        .map(|secret| two_factor::otpauth_url(secret, &user.username));
    let recovery_codes: Vec<String> = session
        .pull::<Vec<String>>("two_factor_recovery_codes")
        .unwrap_or_default();

    inertia::render(
        "Settings/TwoFactor",
        props! {
            enabled,
            pending_secret,
            otpauth_url => otpauth,
            recovery_codes,
        },
    )
}

/// `POST /settings/two-factor`: generates a fresh secret (not yet enabled until a code confirms).
pub async fn start(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if user.two_factor_confirmed_at.is_some() {
        return Ok(Redirect::to("/settings/two-factor").with("status", "Two-factor authentication is already enabled."));
    }
    let secret = two_factor::generate_secret();
    update!(user {
        two_factor_secret: Some(secret)
    })
    .await?;

    Ok(Redirect::to("/settings/two-factor").with(
        "status",
        "Scan the secret with your authenticator app, then confirm a code.",
    ))
}

/// `POST /settings/two-factor/confirm`: a valid code confirms the pending secret.
pub async fn confirm(
    session: Session,
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ConfirmCode>,
) -> laravel::Result<Redirect> {
    let Some(secret) = user.two_factor_secret.clone() else {
        invalid!(code => "Start the two-factor setup first.");
    };
    if !two_factor::verify(&secret, &form.code) {
        invalid!(code => "The code does not match.");
    }
    let now: laravel::time::Timestamp = laravel::now().into();
    update!(user {
        two_factor_confirmed_at: Some(now)
    })
    .await?;
    for old in TwoFactorRecoveryCode::query()
        .filter(TwoFactorRecoveryCode::user_id.eq(user.id))
        .get()
        .await?
    {
        old.delete().await?;
    }
    let codes = two_factor::generate_recovery_codes();
    for code in &codes {
        create!(TwoFactorRecoveryCode {
            user: &user,
            code_hash: two_factor::hash_recovery_code(code).as_str(),
            used_at: None,
        })
        .await?;
    }
    session.put("two_factor_recovery_codes", &codes);

    Ok(Redirect::to("/settings/two-factor").with(
        "status",
        "Two-factor authentication enabled. Save these recovery codes now: they are shown once.",
    ))
}

/// `DELETE /settings/two-factor`: disables two-factor authentication after confirming the
/// account password.
pub async fn disable(
    Authenticated(mut user): Authenticated<User>,
    Valid(_form): Valid<DisableTwoFactor>,
) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None,
        two_factor_confirmed_at: None,
    })
    .await?;
    for row in TwoFactorRecoveryCode::query()
        .filter(TwoFactorRecoveryCode::user_id.eq(user.id))
        .get()
        .await?
    {
        row.delete().await?;
    }

    Ok(Redirect::to("/settings/two-factor").with("status", "Two-factor authentication disabled."))
}

/// `GET /two-factor-challenge`: the second login step for accounts with confirmed two-factor
/// authentication.
pub async fn show_challenge(session: Session) -> laravel::Result<Response> {
    if session.get::<u64>("two_factor_user_id").is_none() {
        return Ok(Redirect::to("/login").into_response());
    }

    Ok(inertia::render("Auth/TwoFactorChallenge", props! {}).into_response())
}

/// `POST /two-factor-challenge`: checks the code and completes the pending login.
pub async fn challenge(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<ChallengeCode>,
) -> laravel::Result<Redirect> {
    let Some(user_id) = session.get::<u64>("two_factor_user_id") else {
        return Ok(Redirect::to("/login"));
    };
    let Some(user) = User::first_where(User::id.eq(user_id)).await? else {
        session.forget("two_factor_user_id");
        return Ok(Redirect::to("/login"));
    };
    if user.is_deleted() {
        session.forget("two_factor_user_id");
        return Ok(Redirect::to("/login"));
    }
    let Some(secret) = user.two_factor_secret.clone() else {
        session.forget("two_factor_user_id");
        return Ok(Redirect::to("/login"));
    };
    let code = form.code.trim().to_owned();
    let looks_like_totp = code.len() == 6 && code.chars().all(|character| character.is_ascii_digit());
    if looks_like_totp {
        if !two_factor::verify(&secret, &code) {
            invalid!(code => "The code does not match.");
        }
    } else {
        let hash = two_factor::hash_recovery_code(&code);
        let Some(mut row) = TwoFactorRecoveryCode::query()
            .filter(
                TwoFactorRecoveryCode::user_id.eq(user.id)
                    & TwoFactorRecoveryCode::code_hash.eq(&hash)
                    & TwoFactorRecoveryCode::used_at.is_null(),
            )
            .first()
            .await?
        else {
            invalid!(code => "The code does not match.");
        };
        let now: laravel::time::Timestamp = laravel::now().into();
        update!(row { used_at: Some(now) }).await?;
    }
    let remember = session.get::<bool>("two_factor_remember").unwrap_or(false);
    session.forget("two_factor_user_id");
    session.forget("two_factor_remember");
    auth.login(&user).remember(remember).await?;

    Ok(Redirect::intended(super::dashboard::show, ()))
}
