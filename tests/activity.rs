use laravel::inertia::AssertablePage;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::models::{Repository, User, Visibility};

async fn repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await
}

fn feed(page: &AssertablePage, key: &str) -> Vec<Value> {
    page.prop(key)
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default()
}

fn has_item(items: &[Value], kind: &str, url_suffix: &str) -> bool {
    items
        .iter()
        .any(|item| item["kind"] == kind && item["url"].as_str().is_some_and(|url| url.ends_with(url_suffix)))
}

fn has_repository(items: &[Value], repository: &str) -> bool {
    items.iter().any(|item| item["repository"] == repository)
}

#[laravel::test]
async fn dashboard_feed_shows_visible_repositories_and_hides_private_ones(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let _public = repository(&alice, "pub", Visibility::Public).await?;
    let _private = repository(&alice, "priv", Visibility::Private).await?;
    let _bobs = repository(&bob, "bobs", Visibility::Public).await?;

    app.post(format!("/{}/pub/issues", alice.username))
        .acting_as(&alice)
        .form([("title", "Public issue"), ("body", "")])
        .await
        .assert_redirect();
    app.post(format!("/{}/priv/issues", alice.username))
        .acting_as(&alice)
        .form([("title", "Secret issue"), ("body", "")])
        .await
        .assert_redirect();
    app.post(format!("/{}/pub/discussions", alice.username))
        .acting_as(&alice)
        .form([("title", "Public chat"), ("body", "")])
        .await
        .assert_redirect();

    // Bob owns bobs and can read alice/pub, never alice/priv.
    let bob_page = app.get("/dashboard").acting_as(&bob).await.assert_inertia();
    let bob_items = feed(&bob_page, "activity");
    assert!(has_item(&bob_items, "issue", "/pub/issues/1"), "{bob_items:?}");
    assert!(
        has_item(&bob_items, "discussion", "/pub/discussions/1"),
        "{bob_items:?}"
    );
    assert!(has_item(&bob_items, "repository", "/bobs"), "{bob_items:?}");
    assert!(has_repository(&bob_items, &format!("{}/pub", alice.username)));
    assert!(
        !bob_items
            .iter()
            .any(|item| item["url"].as_str().is_some_and(|url| url.contains("/priv"))),
        "private repository activity leaked: {bob_items:?}"
    );
    assert!(
        !bob_items.iter().any(|item| item["title"] == "Secret issue"),
        "private issue leaked: {bob_items:?}"
    );

    // Alice sees her private repository's activity too.
    let alice_page = app.get("/dashboard").acting_as(&alice).await.assert_inertia();
    let alice_items = feed(&alice_page, "activity");
    assert!(has_item(&alice_items, "issue", "/priv/issues/1"), "{alice_items:?}");
    assert!(has_repository(&alice_items, &format!("{}/priv", alice.username)));

    Ok(())
}

#[laravel::test]
async fn profile_activity_is_public_only_for_guests_and_viewer_limited(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let _public = repository(&alice, "pub", Visibility::Public).await?;
    let _private = repository(&alice, "priv", Visibility::Private).await?;

    app.post(format!("/{}/pub/issues", alice.username))
        .acting_as(&alice)
        .form([("title", "Public issue"), ("body", "")])
        .await
        .assert_redirect();
    app.post(format!("/{}/priv/issues", alice.username))
        .acting_as(&alice)
        .form([("title", "Secret issue"), ("body", "")])
        .await
        .assert_redirect();

    // Guests see only the public repository's events on the profile.
    let guest_page = app.get(format!("/users/{}", alice.username)).await.assert_inertia();
    let guest_items = feed(&guest_page, "activity");
    assert!(has_item(&guest_items, "issue", "/pub/issues/1"), "{guest_items:?}");
    assert!(has_repository(&guest_items, &format!("{}/pub", alice.username)));
    assert!(
        !guest_items
            .iter()
            .any(|item| item["url"].as_str().is_some_and(|url| url.contains("/priv"))),
        "a guest saw private activity: {guest_items:?}"
    );

    // Another signed-in user still doesn't see the private repository.
    let bob_page = app
        .get(format!("/users/{}", alice.username))
        .acting_as(&bob)
        .await
        .assert_inertia();
    let bob_items = feed(&bob_page, "activity");
    assert!(
        !bob_items.iter().any(|item| item["title"] == "Secret issue"),
        "{bob_items:?}"
    );
    assert!(has_item(&bob_items, "issue", "/pub/issues/1"), "{bob_items:?}");

    // The owner sees their own private activity on their profile.
    let alice_page = app
        .get(format!("/users/{}", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia();
    let alice_items = feed(&alice_page, "activity");
    assert!(has_item(&alice_items, "issue", "/priv/issues/1"), "{alice_items:?}");

    Ok(())
}
