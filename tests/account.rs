use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{PersonalAccessToken, Repository, SshKey, User, Visibility};

const SAMPLE_KEY: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl ada@example.com";

#[laravel::test]
async fn a_user_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Ada Lovelace"), ("bio", "Computing pioneer")])
        .await
        .assert_redirect();

    let updated = User::first_where(User::id.eq(user.id)).await?.expect("user exists");
    assert_eq!(updated.name, "Ada Lovelace");
    assert_eq!(updated.bio.as_deref(), Some("Computing pioneer"));

    Ok(())
}

#[laravel::test]
async fn a_user_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_redirect();

    let updated = User::first_where(User::id.eq(user.id)).await?.expect("user exists");
    assert!(laravel::hash::check("a-new-password", updated.password.as_ref().expect("password hash")).await);

    Ok(())
}

#[laravel::test]
async fn a_wrong_current_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings")
        .form([
            ("current_password", "not-my-password"),
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn a_user_can_create_and_revoke_a_personal_access_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/tokens")
        .acting_as(&user)
        .from("/settings/tokens")
        .form([("name", "laptop")])
        .await
        .assert_redirect_back()
        .assert_session_where("status", |status: String| status.contains("gfr_"));

    let token = PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .first()
        .await?
        .expect("the token exists");
    assert_eq!(token.name, "laptop");
    assert!(token.token_prefix.starts_with("gfr_"));
    assert_eq!(token.token_hash.len(), 64, "only the SHA-256 hash is stored");

    app.get("/settings/tokens")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Settings/Tokens")
        .has_count("tokens", 1);

    app.delete(format!("/settings/tokens/{}", token.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(
        PersonalAccessToken::first_where(PersonalAccessToken::id.eq(token.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn a_user_can_not_revoke_someone_elses_token(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let generated = PersonalAccessToken::generate();
    let token = create!(PersonalAccessToken {
        user: &owner,
        name: "laptop",
        token_hash: generated.hash,
        token_prefix: generated.prefix,
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    app.delete(format!("/settings/tokens/{}", token.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    assert!(
        PersonalAccessToken::first_where(PersonalAccessToken::id.eq(token.id))
            .await?
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn a_user_can_register_an_ssh_key(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/ssh-keys")
        .acting_as(&user)
        .form([("title", "laptop"), ("public_key", SAMPLE_KEY)])
        .await
        .assert_redirect();

    let key = SshKey::query()
        .filter(SshKey::user_id.eq(user.id))
        .first()
        .await?
        .expect("the key exists");
    assert_eq!(key.title, "laptop");
    assert!(key.fingerprint.starts_with("SHA256:"));

    app.post("/settings/ssh-keys")
        .acting_as(&user)
        .from("/settings/ssh-keys")
        .form([("title", "again"), ("public_key", SAMPLE_KEY)])
        .await
        .assert_redirect_back_with_errors(&["public_key"]);

    app.post("/settings/ssh-keys")
        .acting_as(&user)
        .from("/settings/ssh-keys")
        .form([("title", "junk"), ("public_key", "not a key")])
        .await
        .assert_redirect_back_with_errors(&["public_key"]);

    Ok(())
}

#[laravel::test]
async fn the_api_requires_a_bearer_token(app: Application) {
    app.get("/api/user").await.assert_unauthorized();
    app.get("/api/user")
        .header("authorization", "Bearer gfr_not-a-real-token")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn the_api_accepts_a_personal_access_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let generated = PersonalAccessToken::generate();
    let token = create!(PersonalAccessToken {
        user: &user,
        name: "cli",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    app.get("/api/user")
        .header("authorization", format!("Bearer {}", generated.plaintext))
        .await
        .assert_ok()
        .assert_json(json!({ "user": { "username": user.username } }))
        .assert_json_missing_path("user.password");

    let used = PersonalAccessToken::first_where(PersonalAccessToken::id.eq(token.id))
        .await?
        .expect("token exists");
    assert!(used.last_used_at.is_some(), "using the token records last_used_at");

    Ok(())
}

#[laravel::test]
async fn the_api_lists_public_repositories_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Repository::factory() { owner: &user, name: "open", visibility: Visibility::Public }).await?;
    create!(Repository::factory() { owner: &user, name: "secret", visibility: Visibility::Private }).await?;

    app.get(format!("/api/users/{}/repositories", user.username))
        .await
        .assert_ok()
        .assert_json(json!([{ "name": "open" }]))
        .assert_json_count(1);

    app.get(format!("/api/repositories/{}/secret", user.username))
        .await
        .assert_not_found();
    app.get(format!("/api/repositories/{}/open", user.username))
        .await
        .assert_ok()
        .assert_json(json!({ "name": "open", "visibility": "public" }));

    Ok(())
}

#[laravel::test]
async fn the_api_publishes_an_openapi_document(app: Application) {
    app.get("/api/openapi.json")
        .await
        .assert_ok()
        .assert_json_path("openapi", "3.1.0");
}

#[laravel::test]
async fn a_user_sets_and_clears_their_avatar_url(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", user.name.clone()),
            ("bio", user.bio.clone().unwrap_or_default()),
            ("avatar_url", "https://example.com/ada.png".to_owned()),
        ])
        .await
        .assert_redirect();
    let updated = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert_eq!(updated.avatar_url.as_deref(), Some("https://example.com/ada.png"));

    // The public profile exposes the avatar.
    app.get(format!("/users/{}", user.username))
        .await
        .assert_inertia()
        .equals("profile.avatar_url", "https://example.com/ada.png");

    // Non-http URLs are refused.
    app.patch("/settings/profile")
        .acting_as(&updated)
        .json(serde_json::json!({
            "name": updated.name.clone(),
            "bio": null,
            "avatar_url": "javascript:alert(1)",
        }))
        .await
        .assert_status(422);

    // An empty value clears the avatar again.
    app.patch("/settings/profile")
        .acting_as(&updated)
        .form([
            ("name", updated.name.clone()),
            ("bio", updated.bio.clone().unwrap_or_default()),
            ("avatar_url", String::new()),
        ])
        .await
        .assert_redirect();
    let cleared = User::first_where(User::id.eq(user.id)).await?.expect("user");
    assert!(cleared.avatar_url.is_none());

    Ok(())
}
