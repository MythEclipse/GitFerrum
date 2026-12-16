use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::engine;
use app::git::storage;
use app::models::{
    Follow, Notification, NotificationKind, Repository, RepositoryStar, RepositoryWatch, User, Visibility,
};

async fn bare_repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

#[laravel::test]
async fn stars_and_watches_toggle_and_watchers_get_notified(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let visitor = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let _repository = bare_repository(&owner, "forge").await?;
    let page = format!("/{}/forge", owner.username);
    let star = format!("{page}/star");
    let watch = format!("{page}/watch");

    app.get(&page)
        .await
        .assert_inertia()
        .equals("stars", 0)
        .equals("starred", false)
        .equals("watching", false);

    app.post(&star).await.assert_redirect_contains("/login");
    app.post(&star).acting_as(&visitor).await.assert_redirect();
    app.post(&star).acting_as(&visitor).await.assert_redirect();
    assert_eq!(RepositoryStar::query().count().await?, 1);
    app.get(&page)
        .acting_as(&visitor)
        .await
        .assert_inertia()
        .equals("stars", 1)
        .equals("starred", true);
    app.get(&page)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("stars", 1)
        .equals("starred", false);

    app.delete(&star).acting_as(&visitor).await.assert_redirect();
    app.get(&page)
        .acting_as(&visitor)
        .await
        .assert_inertia()
        .equals("stars", 0)
        .equals("starred", false);

    app.post(&watch).acting_as(&visitor).await.assert_redirect();
    assert_eq!(RepositoryWatch::query().count().await?, 1);
    app.get(&page)
        .acting_as(&visitor)
        .await
        .assert_inertia()
        .equals("watching", true);

    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&reporter)
        .form([("title", "Watched issue"), ("body", "")])
        .await
        .assert_redirect();
    let notified = Notification::query()
        .filter(Notification::user_id.eq(visitor.id))
        .get()
        .await?;
    assert_eq!(notified.len(), 1);
    assert_eq!(notified[0].kind, NotificationKind::IssueOpened);
    assert_eq!(notified[0].actor_id, reporter.id);

    app.delete(&watch).acting_as(&visitor).await.assert_redirect();
    assert_eq!(RepositoryWatch::query().count().await?, 0);
    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&reporter)
        .form([("title", "Unwatched issue"), ("body", "")])
        .await
        .assert_redirect();
    assert_eq!(
        Notification::query()
            .filter(Notification::user_id.eq(visitor.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn following_counts_are_shown_and_guarded(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let page = format!("/users/{}", alice.username);
    let follow = format!("{page}/follow");

    app.get(&page)
        .await
        .assert_inertia()
        .component("Users/Show")
        .equals("followers", 0)
        .equals("following", 0)
        .equals("is_following", false)
        .equals("can_follow", false);

    app.post(&follow).await.assert_redirect_contains("/login");
    app.post(&follow).acting_as(&bob).await.assert_redirect();
    app.post(&follow).acting_as(&bob).await.assert_redirect();
    assert_eq!(Follow::query().count().await?, 1);

    app.get(&page)
        .acting_as(&bob)
        .await
        .assert_inertia()
        .equals("followers", 1)
        .equals("is_following", true)
        .equals("can_follow", true);
    app.get(&page)
        .acting_as(&alice)
        .await
        .assert_inertia()
        .equals("followers", 1)
        .equals("can_follow", false);
    app.get(format!("/users/{}", bob.username))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .equals("followers", 0)
        .equals("following", 1);

    app.post(format!("/users/{}/follow", bob.username))
        .acting_as(&bob)
        .json(json!({}))
        .await
        .assert_status(422);
    app.post("/users/nobody-here/follow")
        .acting_as(&bob)
        .await
        .assert_not_found();

    app.delete(&follow).acting_as(&bob).await.assert_redirect();
    assert_eq!(Follow::query().count().await?, 0);
    app.get(&page)
        .acting_as(&bob)
        .await
        .assert_inertia()
        .equals("followers", 0)
        .equals("is_following", false);

    Ok(())
}
