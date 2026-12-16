use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Webhook;

/// One attempt to deliver a webhook event: the JSON body that was sent and what came back.
#[model]
pub struct WebhookDelivery {
    pub id: u64,
    pub webhook_id: u64,
    pub event: String,
    pub payload: String,
    pub response_status: Option<i32>,
    pub response_body: Option<String>,
    pub error: Option<String>,
    pub attempts: i32,
    pub delivered_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub webhook: BelongsTo<Webhook>,
}
