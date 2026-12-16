use laravel::mail;
use laravel::testing::prelude::*;

use app::mail::PasswordReset;
use app::models::{PasswordResetToken, User};

#[laravel::test]
async fn a_password_reset_link_is_emailed_and_consumed_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    // Unknown addresses get the same answer and no email.
    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect();
    mail.assert_not_sent::<PasswordReset>();

    app.post("/forgot-password")
        .form([("email", user.email.clone())])
        .await
        .assert_redirect();
    let sent = mail.sent::<PasswordReset>();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].has_to(&user.email));
    let url = sent[0].mailable().url.clone();
    assert!(url.ends_with(&format!(
        "/reset-password/{}",
        url.rsplit('/').next().unwrap_or_default()
    )));
    let token = url.rsplit('/').next().unwrap_or_default().to_owned();
    assert_eq!(
        PasswordResetToken::query()
            .filter(PasswordResetToken::user_id.eq(user.id))
            .count()
            .await?,
        1
    );

    // The reset page renders with the token as a prop.
    app.get(format!("/reset-password/{token}"))
        .await
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("token", token.clone());

    // A wrong token is refused.
    app.post("/reset-password")
        .json(serde_json::json!({
            "token": "not-a-real-token",
            "email": user.email.clone(),
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await
        .assert_status(422);

    // The emailed token sets the new password and is deleted.
    app.post("/reset-password")
        .json(serde_json::json!({
            "token": token.clone(),
            "email": user.email.clone(),
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await
        .assert_redirect_to("/login");
    assert_eq!(
        PasswordResetToken::query()
            .filter(PasswordResetToken::user_id.eq(user.id))
            .count()
            .await?,
        0
    );
    app.post("/login")
        .from("/login")
        .form([("email", user.email.clone()), ("password", "password".to_owned())])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    app.post("/login")
        .form([
            ("email", user.email.clone()),
            ("password", "new-password-123".to_owned()),
        ])
        .await
        .assert_redirect_to("/dashboard");

    // A consumed token cannot be used again.
    app.post("/reset-password")
        .json(serde_json::json!({
            "token": token,
            "email": user.email.clone(),
            "password": "another-password-456",
            "password_confirmation": "another-password-456",
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn expired_password_reset_tokens_are_refused(app: Application) -> laravel::Result<()> {
    use laravel::model::update;
    use laravel::time::ToSpan;

    let user = User::factory().create().await?;
    let mail = mail::fake();
    app.post("/forgot-password")
        .form([("email", user.email.clone())])
        .await
        .assert_redirect();
    let url = mail.sent::<PasswordReset>()[0].mailable().url.clone();
    let token = url.rsplit('/').next().unwrap_or_default().to_owned();
    let mut row = PasswordResetToken::query()
        .filter(PasswordResetToken::user_id.eq(user.id))
        .first()
        .await?
        .expect("the token row exists");
    let past: laravel::time::Timestamp = laravel::now().minus(1.minutes()).into();
    update!(row { expires_at: past }).await?;

    app.post("/reset-password")
        .json(serde_json::json!({
            "token": token,
            "email": user.email.clone(),
            "password": "new-password-123",
            "password_confirmation": "new-password-123",
        }))
        .await
        .assert_status(422);

    Ok(())
}
