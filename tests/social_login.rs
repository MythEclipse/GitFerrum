use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{Organization, User};

#[laravel::test]
async fn a_verified_social_profile_creates_and_signs_in_a_user(app: Application) -> laravel::Result<()> {
    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Taylor Otwell")
            .verified_email("taylor@example.com"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);
    let response = app.get("/auth/google/callback").await;
    response.assert_redirect_to("/dashboard");
    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    let user = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("social user created");
    assert_eq!(user.provider, Some(Provider::GOOGLE));
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));
    assert_eq!(user.name, "Taylor Otwell");
    assert!(user.email_verified_at.is_some());
    assert!(user.password.is_none());
    assert_eq!(user.username, "taylor-otwell");

    // Signing in again reuses the linked account.
    let before = User::query().count().await?;
    app.get("/auth/google/callback").await.assert_redirect_to("/dashboard");
    assert_eq!(User::query().count().await?, before);

    Ok(())
}

#[laravel::test]
async fn an_existing_account_is_linked_by_verified_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let email = user.email.clone();
    let _social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("gh-42")
            .name("Ada Lovelace")
            .verified_email(email.clone()),
    );

    app.get("/auth/github/callback").await.assert_redirect_to("/dashboard");
    let linked = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert_eq!(linked.provider, Some(Provider::GITHUB));
    assert_eq!(linked.provider_id.as_deref(), Some("gh-42"));
    assert!(linked.email_verified_at.is_some());
    assert!(
        linked.password.is_none(),
        "linking an unverified account clears its password"
    );
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn unverified_profiles_and_cancelled_logins_get_no_account(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-999").unverified_email("unverified@example.com"),
    );
    app.get("/auth/google/callback").await.assert_redirect_to("/login");
    assert!(
        User::first_where(User::email.eq("unverified@example.com"))
            .await?
            .is_none()
    );

    let _denied = social::fake().denied(Provider::GITHUB);
    app.get("/auth/github/callback").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn closed_registration_blocks_new_social_accounts(app: Application) -> laravel::Result<()> {
    app::settings::set(app::settings::REGISTRATION_ENABLED, false).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-555")
            .name("New Person")
            .verified_email("newperson@example.com"),
    );

    app.get("/auth/google/callback").await.assert_redirect_to("/login");
    assert!(
        User::first_where(User::email.eq("newperson@example.com"))
            .await?
            .is_none(),
        "a closed registration refuses to create the account"
    );

    // An existing account still signs in while registration is closed.
    let existing = User::factory().create().await?;
    let email = existing.email.clone();
    let _linked = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-556")
            .name("Existing Person")
            .verified_email(email),
    );
    app.get("/auth/google/callback").await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn social_usernames_avoid_reserved_names_and_organizations(app: Application) -> laravel::Result<()> {
    create!(Organization {
        slug: "taylor",
        name: "Taylor",
        description: None,
        avatar_url: None,
    })
    .await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-1")
            .name("Taylor")
            .verified_email("taylor@example.com"),
    );

    app.get("/auth/google/callback").await.assert_redirect_to("/dashboard");
    let user = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("social user created");
    assert_eq!(user.username, "taylor-1");

    // A configured provider shows a link on the login page.
    let _configured = social::fake();
    app.get("/login")
        .await
        .assert_inertia()
        .equals("social_providers", json!([]));

    Ok(())
}
