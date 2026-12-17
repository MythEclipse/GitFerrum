use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn a_guest_can_register(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("username", "ada"),
            ("email", "ada@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    let user = User::first_where(User::username.eq("ada"))
        .await?
        .expect("the user was created");
    assert_eq!(user.name, "Ada Lovelace");
    assert_eq!(user.email, "ada@example.com");

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn registration_rejects_an_invalid_username(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("username", "Ada Lovelace!"),
            ("email", "ada@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_back_with_errors(&["username"]);

    assert!(User::first_where(User::username.eq("Ada Lovelace!")).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn registration_rejects_a_reserved_username(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Settings Person"),
            ("username", "settings"),
            ("email", "settings@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_back_with_errors(&["username"]);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_a_taken_username(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "ada" }).await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Another Ada"),
            ("username", "ada"),
            ("email", "ada2@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_back_with_errors(&["username"]);

    Ok(())
}

#[laravel::test]
async fn a_user_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.clone()), ("password", "password".to_owned())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard");

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();
    app.get("/dashboard").await.assert_redirect_contains("/login");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.clone()), ("password", "wrong-password".to_owned())])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_suspended_user_can_not_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.clone()), ("password", "password".to_owned())])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/settings").await.assert_redirect_contains("/login");
    app.get("/dashboard").await.assert_redirect_contains("/login");
}

#[laravel::test]
async fn the_register_page_is_closed_when_registration_is_off(app: Application) -> laravel::Result<()> {
    app::settings::set(app::settings::REGISTRATION_ENABLED, false).await?;

    app.get("/register").await.assert_redirect_to("/login");

    app::settings::set(app::settings::REGISTRATION_ENABLED, true).await?;
    app.get("/register").await.assert_inertia().component("Auth/Register");

    Ok(())
}
