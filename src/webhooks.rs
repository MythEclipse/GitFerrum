use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};
use sha2::Sha256;

use crate::models::{Repository, User, Webhook, WebhookDelivery};

/// Every event a webhook can subscribe to.
pub const EVENTS: [&str; 10] = [
    "push",
    "issue_opened",
    "issue_commented",
    "issue_closed",
    "pull_request_opened",
    "pull_request_commented",
    "pull_request_closed",
    "pull_request_reviewed",
    "pull_request_merged",
    "release_published",
];

/// A delivery that hasn't answered within this many seconds is recorded as failed.
const DELIVERY_TIMEOUT_SECS: i64 = 5;
/// Stored response bodies are cut to this many bytes to keep delivery rows small.
const RESPONSE_EXCERPT: usize = 2_000;

/// Sends `event` to every active webhook of `repository` that listens to it. Each attempt is
/// recorded as a [`WebhookDelivery`] with the status, a body excerpt, or the error.
pub async fn dispatch(repository: &Repository, actor: &User, event: &str, data: Value) -> laravel::Result<()> {
    let hooks = Webhook::query()
        .filter(Webhook::repository_id.eq(repository.id) & Webhook::active.eq(true))
        .order_by(Webhook::id)
        .get()
        .await?;
    if hooks.is_empty() {
        return Ok(());
    }

    let body = json!({
        "event": event,
        "repository": { "name": repository.name },
        "sender": { "username": actor.username },
        "data": data,
    })
    .to_string();

    for hook in hooks.into_iter().filter(|hook| hook.listens_to(event)) {
        let delivery = create!(WebhookDelivery {
            webhook: &hook,
            event: event,
            payload: body.clone(),
            response_status: None,
            response_body: None,
            error: None,
            attempts: 0,
            delivered_at: None,
        })
        .await?;
        deliver(&hook, &delivery, &body).await?;
    }

    Ok(())
}

/// The `sha256=` HMAC of the body, sent as `X-GitFerrum-Signature-256` when a secret is set.
pub fn sign(secret: &str, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(body);
    let digest = mac.finalize().into_bytes();

    format!("sha256={}", hex::encode(digest))
}

async fn deliver(hook: &Webhook, delivery: &WebhookDelivery, body: &str) -> laravel::Result<()> {
    let mut request = client::post(&hook.url)
        .header("content-type", "application/json")
        .header("x-gitferrum-event", delivery.event.clone())
        .header("x-gitferrum-delivery", delivery.id.to_string())
        .timeout(DELIVERY_TIMEOUT_SECS.seconds());
    if let Some(secret) = hook.secret.as_deref().filter(|secret| !secret.is_empty()) {
        request = request.header("x-gitferrum-signature-256", sign(secret, body.as_bytes()));
    }

    let now: Timestamp = laravel::now().into();
    let mut delivery = WebhookDelivery::first_where(WebhookDelivery::id.eq(delivery.id))
        .await?
        .expect("the delivery was just created");
    match request.body(body.to_owned(), "application/json").await {
        Ok(response) => {
            let status = i32::from(response.status().as_u16());
            crate::metrics::get().record_webhook((200..300).contains(&status));
            let text = response.text();
            let excerpt = truncate(text.as_ref());
            update!(delivery {
                response_status: Some(status),
                response_body: Some(excerpt),
                error: None::<String>,
                attempts: delivery.attempts + 1,
                delivered_at: Some(now),
            })
            .await?;
        }
        Err(error) => {
            crate::metrics::get().record_webhook(false);
            update!(delivery {
                response_status: None::<i32>,
                response_body: None::<String>,
                error: Some(error.to_string()),
                attempts: delivery.attempts + 1,
                delivered_at: Some(now),
            })
            .await?;
        }
    }

    Ok(())
}

/// Retries failed deliveries (no response, or a status outside 200–299) of active webhooks,
/// oldest first, up to `max_attempts` total attempts each and at most `limit` deliveries per
/// call. Returns how many were retried.
pub async fn retry_failed(limit: u64, max_attempts: i32) -> laravel::Result<usize> {
    use laravel::db::{self, col};

    let deliveries: Vec<WebhookDelivery> = db::table("webhook_deliveries")
        .filter(
            col("attempts").lt(max_attempts)
                & (col("response_status").is_null() | col("response_status").lt(200) | col("response_status").ge(300)),
        )
        .order_by(col("id"))
        .limit(limit)
        .get()
        .await?;
    let mut retried = 0;
    for delivery in deliveries {
        let Some(hook) = Webhook::first_where(Webhook::id.eq(delivery.webhook_id)).await? else {
            continue;
        };
        if !hook.active {
            continue;
        }
        deliver(&hook, &delivery, &delivery.payload.clone()).await?;
        retried += 1;
    }

    Ok(retried)
}

fn truncate(text: &str) -> String {
    if text.len() <= RESPONSE_EXCERPT {
        return text.to_owned();
    }
    let mut end = RESPONSE_EXCERPT;
    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text[..end].to_owned()
}

#[cfg(test)]
mod tests {
    use rand::Rng;

    use super::sign;

    fn random_secret() -> String {
        let mut bytes = [0u8; 16];
        rand::rng().fill_bytes(&mut bytes);
        hex::encode(bytes)
    }

    #[test]
    fn signatures_are_hex_hmac_sha256() {
        let secret = random_secret();
        let other = random_secret();
        let signature = sign(&secret, b"{\"event\":\"push\"}");
        assert!(signature.starts_with("sha256="));
        assert_eq!(signature.len(), "sha256=".len() + 64);
        assert_ne!(signature, sign(&other, b"{\"event\":\"push\"}"));
    }
}
