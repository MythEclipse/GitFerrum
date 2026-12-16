use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::User;
use app::two_factor;

async fn enable(user: &User) -> laravel::Result<String> {
    let secret = two_factor::generate_secret();
    let confirmed: laravel::time::Timestamp = laravel::now().into();
    let mut user = User::first_where(User::id.eq(user.id)).await?.expect("user");
    update!(user {
        two_factor_secret: Some(secret.clone()),
        two_factor_confirmed_at: Some(confirmed),
    })
    .await?;

    Ok(secret)
}

#[laravel::test]
async fn two_factor_setup_confirms_a_code_and_disable_needs_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/settings/two-factor").await.assert_redirect_contains("/login");
    app.post("/settings/two-factor")
        .await
        .assert_redirect_contains("/login");

    // Starting generates a pending secret with its otpauth link.
    app.post("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/two-factor");
    let user = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert!(user.two_factor_secret.is_some(), "the secret was stored");
    let page = app.get("/settings/two-factor").acting_as(&user).await.assert_inertia();
    page.component("Settings/TwoFactor")
        .equals("enabled", false)
        .equals("pending_secret", page.prop("pending_secret"));
    let secret = page
        .prop("pending_secret")
        .and_then(|value| value.as_str())
        .expect("pending secret")
        .to_owned();
    let otpauth = page
        .prop("otpauth_url")
        .and_then(|value| value.as_str())
        .expect("otpauth url")
        .to_owned();
    assert!(otpauth.starts_with("otpauth://totp/GitFerrum:"));

    // A wrong code is refused; the current code confirms and enables.
    app.post("/settings/two-factor/confirm")
        .acting_as(&user)
        .json(json!({ "code": "000000" }))
        .await
        .assert_status(422);
    let code = two_factor::current_code(&secret).expect("code");
    app.post("/settings/two-factor/confirm")
        .acting_as(&user)
        .json(json!({ "code": code }))
        .await
        .assert_redirect_to("/settings/two-factor");
    let enabled = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert!(enabled.two_factor_confirmed_at.is_some());
    let user = enabled.clone();
    app.get("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("enabled", true)
        .equals("pending_secret", serde_json::Value::Null);

    // Disabling needs the current password.
    app.delete("/settings/two-factor")
        .acting_as(&user)
        .json(json!({ "current_password": "wrong-password" }))
        .await
        .assert_status(422);
    app.delete("/settings/two-factor")
        .acting_as(&user)
        .json(json!({ "current_password": "password" }))
        .await
        .assert_redirect_to("/settings/two-factor");
    let disabled = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert!(disabled.two_factor_secret.is_none());
    assert!(disabled.two_factor_confirmed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn sign_in_asks_for_a_two_factor_code_when_enabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let secret = enable(&user).await?;

    // The password step does not sign the user in; it leads to the challenge page.
    let login = app
        .post("/login")
        .form([("email", user.email.clone()), ("password", "password".to_owned())])
        .await;
    login.assert_redirect_to("/two-factor-challenge").assert_guest();
    app.get("/two-factor-challenge")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Auth/TwoFactorChallenge");

    // A wrong code keeps the visitor at the challenge.
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .from("/two-factor-challenge")
        .json(json!({ "code": "000000" }))
        .await
        .assert_status(422);
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_contains("/login");

    // The current code completes the sign-in.
    let code = two_factor::current_code(&secret).expect("code");
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .json(json!({ "code": code }))
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_challenge_page_redirects_without_a_pending_login(app: Application) -> laravel::Result<()> {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
    app.post("/two-factor-challenge")
        .json(json!({ "code": "123456" }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}
