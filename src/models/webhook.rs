use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Repository, WebhookDelivery};
use crate::webhooks::EVENTS;

/// An outbound webhook: a URL told about chosen events in one repository. `events` stores the
/// JSON array of event names (see `crate::webhooks::EVENTS`).
#[model]
pub struct Webhook {
    pub id: u64,
    pub repository_id: u64,
    pub url: String,
    pub secret: Option<String>,
    pub events: String,
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[has_many]
    pub deliveries: HasMany<WebhookDelivery>,
}

impl Webhook {
    pub fn event_list(&self) -> Vec<String> {
        serde_json::from_str(&self.events).unwrap_or_default()
    }

    pub fn listens_to(&self, event: &str) -> bool {
        self.event_list().iter().any(|name| name == event)
    }

    pub fn encode_events(events: &[String]) -> String {
        let known: Vec<&String> = events.iter().filter(|event| EVENTS.contains(&event.as_str())).collect();

        serde_json::to_string(&known).unwrap_or_else(|_| "[]".to_owned())
    }
}

#[factory(Webhook)]
pub struct WebhookFactory;

impl WebhookFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Webhook> {
        create!(Webhook {
            repository: Repository::factory(),
            url: "https://example.com/hook",
            secret: None,
            events: Webhook::encode_events(&["issue_opened".to_owned()]),
            active: true,
        })
    }
}
