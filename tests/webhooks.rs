use laravel::http::client as http_client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{Repository, User, Visibility, Webhook, WebhookDelivery};
use app::webhooks;

async fn public_repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await
}

async fn make_webhook(repository: &Repository, url: &str, events: &[&str], active: bool) -> laravel::Result<Webhook> {
    let events: Vec<String> = events.iter().map(|event| (*event).to_owned()).collect();
    create!(Webhook {
        repository: repository,
        url: url,
        secret: None,
        events: Webhook::encode_events(&events),
        active: active,
    })
    .await
}

#[laravel::test]
async fn webhook_settings_are_admin_only_and_validated(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = public_repository(&owner, "forge").await?;
    let settings = format!("/{}/forge/settings/webhooks", owner.username);

    app.get(&settings).acting_as(&other).await.assert_forbidden();
    app.post(&settings)
        .acting_as(&other)
        .json(json!({ "url": "https://x.example.com", "events": ["push"] }))
        .await
        .assert_forbidden();

    app.get(&settings)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Repositories/Webhooks")
        .has_count("webhooks", 0)
        .equals("events.0", "push");

    app.post(&settings)
        .acting_as(&owner)
        .from(&settings)
        .form([("url", "ftp://nope"), ("events[]", "push")])
        .await
        .assert_redirect_back_with_errors(&["url"]);
    app.post(&settings)
        .acting_as(&owner)
        .from(&settings)
        .form([("url", "https://hooks.example.com/a")])
        .await
        .assert_redirect_back_with_errors(&["events"]);
    app.post(&settings)
        .acting_as(&owner)
        .from(&settings)
        .form([("url", "https://hooks.example.com/a"), ("events[]", "nope")])
        .await
        .assert_redirect_back_with_errors(&["events"]);

    app.post(&settings)
        .acting_as(&owner)
        .form([
            ("url", "https://hooks.example.com/a"),
            ("secret", "topsecret"),
            ("events[]", "push"),
            ("events[]", "issue_opened"),
        ])
        .await
        .assert_redirect();

    let hook = Webhook::first_where(Webhook::repository_id.eq(repository.id))
        .await?
        .expect("the webhook exists");
    assert_eq!(hook.url, "https://hooks.example.com/a");
    assert_eq!(hook.secret.as_deref(), Some("topsecret"));
    assert!(hook.active);
    assert_eq!(hook.event_list(), vec!["push".to_owned(), "issue_opened".to_owned()]);

    app.get(&settings)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("webhooks", 1)
        .equals("webhooks.0.url", "https://hooks.example.com/a")
        .equals("webhooks.0.has_secret", true)
        .equals("webhooks.0.active", true)
        .has_count("webhooks.0.events", 2);

    app.patch(format!("{settings}/{}", hook.id))
        .acting_as(&owner)
        .json(json!({
            "url": "https://hooks.example.com/b",
            "events": ["issue_commented"],
            "active": false,
        }))
        .await
        .assert_redirect();
    let edited = Webhook::first_where(Webhook::id.eq(hook.id))
        .await?
        .expect("the webhook exists");
    assert_eq!(edited.url, "https://hooks.example.com/b");
    assert_eq!(edited.event_list(), vec!["issue_commented".to_owned()]);
    assert!(!edited.active);
    assert!(edited.secret.is_none(), "a blank secret removes it");

    app.delete(format!("{settings}/{}", hook.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert!(Webhook::first_where(Webhook::id.eq(hook.id)).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn matching_webhooks_receive_events_with_a_signature(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let repository = public_repository(&owner, "forge").await?;
    let subscribed = create!(Webhook {
        repository: &repository,
        url: "https://hooks.example.com/subscribed",
        secret: Some("s3cr3t".to_owned()),
        events: Webhook::encode_events(&["issue_opened".to_owned()]),
        active: true,
    })
    .await?;
    let _inactive = make_webhook(
        &repository,
        "https://hooks.example.com/inactive",
        &["issue_opened"],
        false,
    )
    .await?;
    let _other_event = make_webhook(&repository, "https://hooks.example.com/push", &["push"], true).await?;
    let comment_hook = make_webhook(
        &repository,
        "https://hooks.example.com/comments",
        &["issue_commented"],
        true,
    )
    .await?;

    let http = http_client::fake().with(
        "hooks.example.com/*",
        http_client::response().status(200).json(json!({ "ok": true })),
    );

    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&reporter)
        .form([("title", "Crash on push"), ("body", "Steps")])
        .await
        .assert_redirect();

    let deliveries = WebhookDelivery::query().order_by(WebhookDelivery::id).get().await?;
    assert_eq!(deliveries.len(), 1, "only the active matching webhook is called");
    let delivery = &deliveries[0];
    assert_eq!(delivery.webhook_id, subscribed.id);
    assert_eq!(delivery.event, "issue_opened");
    assert_eq!(delivery.response_status, Some(200));
    assert!(delivery.delivered_at.is_some());
    assert!(delivery.payload.contains("\"event\":\"issue_opened\""));
    assert!(delivery.payload.contains("Crash on push"));
    http.assert_sent_count(1);
    http.assert_sent(|request| {
        request.url() == "https://hooks.example.com/subscribed"
            && request.header("x-gitferrum-event") == Some("issue_opened")
            && request.header("content-type") == Some("application/json")
            && request.has_header("x-gitferrum-signature-256", &webhooks::sign("s3cr3t", request.body()))
            && request.header("x-gitferrum-delivery").is_some()
    });

    app.post(format!("/{}/forge/issues/1/comments", owner.username))
        .acting_as(&reporter)
        .form([("body", "Me too")])
        .await
        .assert_redirect();

    let deliveries = WebhookDelivery::query().order_by(WebhookDelivery::id).get().await?;
    assert_eq!(deliveries.len(), 2);
    assert_eq!(deliveries[1].webhook_id, comment_hook.id);
    assert_eq!(deliveries[1].event, "issue_commented");
    assert!(deliveries[1].payload.contains("Me too"));
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.url() == "https://hooks.example.com/comments" && request.header("x-gitferrum-signature-256").is_none()
    });

    Ok(())
}

#[laravel::test]
async fn failed_deliveries_record_the_error(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = public_repository(&owner, "forge").await?;
    let hook = make_webhook(&repository, "https://fail.example.com/hook", &["issue_opened"], true).await?;

    let _http = http_client::fake().with("fail.example.com/*", http_client::failed_connection());

    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&owner)
        .form([("title", "Nothing listens"), ("body", "")])
        .await
        .assert_redirect();

    let delivery = WebhookDelivery::first_where(WebhookDelivery::webhook_id.eq(hook.id))
        .await?
        .expect("the delivery is recorded");
    assert_eq!(delivery.event, "issue_opened");
    assert!(delivery.response_status.is_none());
    assert!(delivery.delivered_at.is_some());
    assert!(
        delivery.error.as_deref().is_some_and(|error| !error.is_empty()),
        "the error is stored"
    );

    Ok(())
}
