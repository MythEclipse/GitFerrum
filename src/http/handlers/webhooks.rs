use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::audit;
use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::{User, Webhook, WebhookDelivery};
use crate::webhooks::EVENTS;

const DELIVERIES_SHOWN: u64 = 5;

#[derive(Serialize)]
pub struct DeliveryRow {
    pub id: u64,
    pub event: String,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub error: Option<String>,
    pub delivered_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct WebhookRow {
    pub id: u64,
    pub url: String,
    pub has_secret: bool,
    pub events: Vec<String>,
    pub active: bool,
    pub deliveries: Vec<DeliveryRow>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct WebhookInput {
    #[validate(required, max_length(500))]
    pub url: String,
    #[validate(max_length(255))]
    pub secret: Option<String>,
    pub events: Vec<String>,
    #[serde(default)]
    pub active: bool,
}

pub async fn index(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_admin(&view)?;
    let hooks = Webhook::query()
        .filter(Webhook::repository_id.eq(view.repository.id))
        .order_by(Webhook::id)
        .get()
        .await?;
    let mut rows = Vec::with_capacity(hooks.len());
    for hook in hooks {
        let deliveries: Vec<DeliveryRow> = WebhookDelivery::query()
            .filter(WebhookDelivery::webhook_id.eq(hook.id))
            .order_by(WebhookDelivery::id.desc())
            .limit(DELIVERIES_SHOWN)
            .get()
            .await?
            .into_iter()
            .map(|delivery| DeliveryRow {
                id: delivery.id,
                event: delivery.event,
                response_status: delivery.response_status,
                response_body: delivery.response_body,
                error: delivery.error,
                delivered_at: delivery.delivered_at,
                created_at: delivery.created_at,
            })
            .collect();
        rows.push(WebhookRow {
            id: hook.id,
            url: hook.url.clone(),
            has_secret: hook.secret.as_deref().is_some_and(|secret| !secret.is_empty()),
            events: hook.event_list(),
            active: hook.active,
            deliveries,
        });
    }

    Ok(inertia::render(
        "Repositories/Webhooks",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            webhooks => rows,
            events => EVENTS,
            can_admin => true,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<WebhookInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_admin(&view)?;
    let url = checked_url(&form.url)?;
    let events = checked_events(&form.events)?;
    let secret = trimmed_secret(&form.secret);

    create!(Webhook {
        repository: &view.repository,
        url: &url,
        secret: secret,
        events: Webhook::encode_events(&events),
        active: true,
    })
    .await?;

    audit::record(
        view.signed_in(),
        "webhook.created",
        format!(
            "Added webhook to {url} in {}/{}",
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Webhook added."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, webhook)): Params<(String, String, u64)>,
    Valid(form): Valid<WebhookInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_admin(&view)?;
    let mut row = find_webhook(&view.repository.id, webhook).await?;
    let url = checked_url(&form.url)?;
    let events = checked_events(&form.events)?;
    let secret = trimmed_secret(&form.secret);

    update!(row {
        url: url.clone(),
        secret: secret,
        events: Webhook::encode_events(&events),
        active: form.active,
    })
    .await?;

    audit::record(
        view.signed_in(),
        "webhook.updated",
        format!(
            "Updated webhook #{} in {}/{}",
            row.id,
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Webhook updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, webhook)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_admin(&view)?;
    let row = find_webhook(&view.repository.id, webhook).await?;
    let url = row.url.clone();
    row.delete().await?;
    audit::record(
        view.signed_in(),
        "webhook.deleted",
        format!(
            "Removed webhook to {url} in {}/{}",
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Webhook removed."))
}

fn ensure_admin(view: &Access) -> laravel::Result<()> {
    if !view.can_administer() {
        laravel::abort!(403);
    }

    Ok(())
}

fn checked_url(input: &str) -> laravel::Result<String> {
    let url = input.trim().to_owned();
    let looks_like_url = (url.starts_with("http://") || url.starts_with("https://"))
        && !url.contains(char::is_whitespace)
        && url.len() > "https://".len();
    if !looks_like_url {
        invalid!(url => "Use an http:// or https:// URL with no spaces.");
    }

    Ok(url)
}

fn checked_events(events: &[String]) -> laravel::Result<Vec<String>> {
    let mut picked: Vec<String> = Vec::new();
    for event in events {
        if !EVENTS.contains(&event.as_str()) {
            invalid!(events => "Pick from the listed events.");
        }
        if !picked.contains(event) {
            picked.push(event.clone());
        }
    }
    if picked.is_empty() {
        invalid!(events => "Pick at least one event.");
    }

    Ok(picked)
}

fn trimmed_secret(secret: &Option<String>) -> Option<String> {
    secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty())
        .map(str::to_owned)
}

async fn find_webhook(repository_id: &u64, id: u64) -> laravel::Result<Webhook> {
    let Some(row) = Webhook::first_where(Webhook::id.eq(id) & Webhook::repository_id.eq(repository_id)).await? else {
        laravel::abort!(404);
    };

    Ok(row)
}
