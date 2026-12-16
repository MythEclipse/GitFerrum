use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{Notification, NotificationKind, Repository, User, Visibility};

async fn repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await
}

#[laravel::test]
async fn discussions_are_listed_viewed_replied_to_and_moderated(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let _repository = repository(&alice, "forge", Visibility::Public).await?;
    let base = format!("/{}/forge", alice.username);

    // Guests read but don't write.
    app.get(format!("{base}/discussions")).await.assert_ok();
    app.get(format!("{base}/discussions/new"))
        .await
        .assert_redirect_contains("/login");
    app.post(format!("{base}/discussions"))
        .form([("title", "Guest thread")])
        .await
        .assert_redirect_contains("/login");

    let body = format!("Thanks @{}, please share thoughts.", alice.username);
    app.post(format!("{base}/discussions"))
        .acting_as(&bob)
        .form([("title", "Welcome"), ("body", body.as_str())])
        .await
        .assert_redirect();

    let page = app.get(format!("{base}/discussions/1")).await.assert_inertia();
    page.equals("discussion.number", 1)
        .equals("discussion.title", "Welcome")
        .equals("discussion.author.username", bob.username.clone())
        .equals("signed_in", false);
    let html = page
        .prop("discussion.body_html")
        .and_then(|value| value.as_str())
        .expect("the body is rendered")
        .to_owned();
    assert!(html.contains(&format!("href=\"/users/{}\"", alice.username)), "{html}");

    let notified = Notification::query()
        .filter(Notification::user_id.eq(alice.id) & Notification::kind.eq(NotificationKind::Mention))
        .get()
        .await?;
    assert_eq!(notified.len(), 1);
    assert_eq!(notified[0].subject, "Welcome");
    assert_eq!(notified[0].url, format!("{base}/discussions/1"));

    // Threads are numbered per repository, newest first in the list.
    app.post(format!("{base}/discussions"))
        .acting_as(&alice)
        .form([("title", "Second"), ("body", "")])
        .await
        .assert_redirect();
    app.get(format!("{base}/discussions"))
        .await
        .assert_inertia()
        .has_count("discussions", 2)
        .equals("discussions.0.number", 2)
        .equals("discussions.1.number", 1);

    // Guests can't reply; signed-in readers can, and mentions notify once more.
    app.post(format!("{base}/discussions/1/replies"))
        .form([("body", "guest reply")])
        .await
        .assert_redirect_contains("/login");
    app.post(format!("{base}/discussions/1/replies"))
        .acting_as(&carol)
        .form([("body", format!("good point @{}", alice.username))])
        .await
        .assert_redirect();
    let shown = app
        .get(format!("{base}/discussions/1"))
        .acting_as(&carol)
        .await
        .assert_inertia();
    shown
        .has_count("replies", 1)
        .equals("replies.0.author.username", carol.username.clone())
        .equals("replies.0.can_delete", true);
    assert_eq!(
        Notification::query()
            .filter(Notification::user_id.eq(alice.id) & Notification::kind.eq(NotificationKind::Mention))
            .count()
            .await?,
        2
    );

    // Only the author (or a writer) may edit the thread.
    app.get(format!("{base}/discussions/1/edit"))
        .acting_as(&carol)
        .await
        .assert_forbidden();
    app.patch(format!("{base}/discussions/1"))
        .acting_as(&carol)
        .json(json!({ "title": "Hijacked" }))
        .await
        .assert_forbidden();
    app.get(format!("{base}/discussions/1/edit"))
        .acting_as(&bob)
        .await
        .assert_inertia()
        .equals("discussion.title", "Welcome");
    app.patch(format!("{base}/discussions/1"))
        .acting_as(&bob)
        .form([("title", "Welcome!"), ("body", "edited body")])
        .await
        .assert_redirect();
    app.get(format!("{base}/discussions/1"))
        .await
        .assert_inertia()
        .equals("discussion.title", "Welcome!");

    // Replies are deleted by their author or a writer, never by a bystander.
    let reply_id = app
        .get(format!("{base}/discussions/1"))
        .acting_as(&bob)
        .await
        .assert_inertia()
        .prop("replies.0.id")
        .and_then(|value| value.as_u64())
        .expect("the reply id");
    app.delete(format!("{base}/discussions/1/replies/{reply_id}"))
        .acting_as(&alice) // the repository owner has write access
        .await
        .assert_redirect();
    app.get(format!("{base}/discussions/1"))
        .await
        .assert_inertia()
        .has_count("replies", 0);

    // Deleting the thread itself.
    app.delete(format!("{base}/discussions/1"))
        .acting_as(&carol)
        .await
        .assert_forbidden();
    app.delete(format!("{base}/discussions/1"))
        .acting_as(&bob)
        .await
        .assert_redirect();
    app.get(format!("{base}/discussions/1")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn private_repository_discussions_are_hidden_from_others(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let other = User::factory().create().await?;
    let _repository = repository(&alice, "secret", Visibility::Private).await?;
    let base = format!("/{}/secret", alice.username);
    app.post(format!("{base}/discussions"))
        .acting_as(&alice)
        .form([("title", "Internal"), ("body", "members only")])
        .await
        .assert_redirect();

    app.get(format!("{base}/discussions"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get(format!("{base}/discussions/1"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get(format!("{base}/discussions"))
        .acting_as(&alice)
        .await
        .assert_ok();

    Ok(())
}
