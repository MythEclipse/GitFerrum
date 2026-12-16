use laravel::mail;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use app::mail::VerifyEmail;
use app::models::{EmailVerificationToken, User};

#[laravel::test]
async fn a_verification_link_marks_the_email_verified_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let mail = mail::fake();

    // Guests cannot request a link.
    app.post("/email/verification-notification")
        .await
        .assert_redirect_contains("/login");

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();
    let sent = mail.sent::<VerifyEmail>();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].has_to(&user.email));
    let url = sent[0].mailable().url.clone();
    let token = url.rsplit('/').next().unwrap_or_default().to_owned();
    assert_eq!(
        EmailVerificationToken::query()
            .filter(EmailVerificationToken::user_id.eq(user.id))
            .count()
            .await?,
        1
    );

    // A wrong token changes nothing.
    app.get("/email/verify/not-a-real-token")
        .await
        .assert_redirect_to("/login");
    let unchanged = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert!(unchanged.email_verified_at.is_none());

    // The emailed token verifies the address and is consumed.
    app.get(format!("/email/verify/{token}"))
        .await
        .assert_redirect_to("/login");
    let verified = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert!(verified.email_verified_at.is_some());
    assert_eq!(
        EmailVerificationToken::query()
            .filter(EmailVerificationToken::user_id.eq(user.id))
            .count()
            .await?,
        0
    );

    // The consumed token is refused and a verified user gets no further links.
    app.get(format!("/email/verify/{token}"))
        .await
        .assert_redirect_to("/login");
    app.post("/email/verification-notification")
        .acting_as(&verified)
        .await
        .assert_redirect();
    mail.assert_sent_times::<VerifyEmail>(1);

    Ok(())
}

#[laravel::test]
async fn expired_verification_tokens_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let mail = mail::fake();
    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();
    let url = mail.sent::<VerifyEmail>()[0].mailable().url.clone();
    let token = url.rsplit('/').next().unwrap_or_default().to_owned();
    let mut row = EmailVerificationToken::query()
        .filter(EmailVerificationToken::user_id.eq(user.id))
        .first()
        .await?
        .expect("the token row exists");
    let past: laravel::time::Timestamp = laravel::now().minus(1.hours()).into();
    update!(row { expires_at: past }).await?;

    app.get(format!("/email/verify/{token}"))
        .await
        .assert_redirect_to("/login");
    let unchanged = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert!(unchanged.email_verified_at.is_none());
    assert_eq!(
        EmailVerificationToken::query()
            .filter(EmailVerificationToken::user_id.eq(user.id))
            .count()
            .await?,
        0
    );

    Ok(())
}
