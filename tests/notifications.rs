use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{Notification, NotificationKind, Repository, User, Visibility};

async fn public_repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await
}

fn kinds_for<'a>(rows: &'a [Notification], user: &User) -> Vec<NotificationKind> {
    rows.iter()
        .filter(|row| row.user_id == user.id)
        .map(|row| row.kind)
        .collect()
}

#[laravel::test]
async fn issue_events_notify_the_people_involved(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let bystander = User::factory().create().await?;
    let _repository = public_repository(&owner, "forge").await?;
    let comments = format!("/{}/forge/issues/1/comments", owner.username);

    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&reporter)
        .form([("title", "Crash on push"), ("body", "Steps")])
        .await
        .assert_redirect();

    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert_eq!(kinds_for(&rows, &owner), vec![NotificationKind::IssueOpened]);
    assert!(kinds_for(&rows, &reporter).is_empty());
    let row = rows.first().expect("the owner was notified");
    assert_eq!(row.actor_id, reporter.id);
    assert_eq!(row.subject, "Crash on push");
    assert_eq!(row.url, format!("/{}/forge/issues/1", owner.username));

    app.post(&comments)
        .acting_as(&bystander)
        .form([("body", "I see it too")])
        .await
        .assert_redirect();
    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert_eq!(
        kinds_for(&rows, &owner),
        vec![NotificationKind::IssueOpened, NotificationKind::IssueCommented]
    );
    assert_eq!(kinds_for(&rows, &reporter), vec![NotificationKind::IssueCommented]);
    assert!(kinds_for(&rows, &bystander).is_empty());

    app.post(&comments)
        .acting_as(&owner)
        .form([("body", "Thanks")])
        .await
        .assert_redirect();
    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert_eq!(kinds_for(&rows, &reporter).len(), 2);
    assert_eq!(kinds_for(&rows, &bystander).len(), 1);

    app.patch(format!("/{}/forge/issues/1/state", owner.username))
        .acting_as(&owner)
        .json(json!({ "state": "closed" }))
        .await
        .assert_redirect();
    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert_eq!(
        kinds_for(&rows, &reporter),
        vec![
            NotificationKind::IssueCommented,
            NotificationKind::IssueCommented,
            NotificationKind::IssueClosed
        ]
    );

    Ok(())
}

#[laravel::test]
async fn the_notification_list_counts_and_clears_unread_items(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let other = User::factory().create().await?;
    let _repository = public_repository(&owner, "forge").await?;

    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&reporter)
        .form([("title", "First"), ("body", "")])
        .await
        .assert_redirect();
    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&reporter)
        .form([("title", "Second"), ("body", "")])
        .await
        .assert_redirect();

    app.get("/notifications")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Notifications/Index")
        .has_count("notifications", 2)
        .equals("unread_count", 2)
        .equals("notifications.0.subject", "Second")
        .equals("notifications.0.unread", true);
    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("notifications_unread", 2);
    app.get("/dashboard")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("notifications_unread", 0);

    let first = Notification::query()
        .filter(Notification::user_id.eq(owner.id))
        .order_by(Notification::id)
        .first()
        .await?
        .expect("a notification exists");

    app.patch(format!("/notifications/{}", first.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.patch(format!("/notifications/{}", first.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get("/notifications")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("unread_count", 1);

    app.post("/notifications/read-all")
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.get("/notifications")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("unread_count", 0)
        .equals("notifications.0.unread", false);

    app.get("/notifications").await.assert_redirect_contains("/login");

    Ok(())
}
