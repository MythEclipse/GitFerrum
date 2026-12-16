use laravel::time::Timestamp;
use serde::Serialize;

use super::profiles::Profile;
use crate::models::User;

/// One entry in an issue or pull request timeline, such as "opened", "commit", "comment",
/// "review", "review_dismissed", "merged" or "closed".
#[derive(Serialize, Clone)]
pub struct TimelineEntry {
    pub kind: &'static str,
    pub at: Timestamp,
    pub actor: Option<Profile>,
    pub summary: String,
    pub body_html: Option<String>,
    pub reference: Option<String>,
}

impl TimelineEntry {
    pub fn new(kind: &'static str, at: Timestamp, actor: Option<&User>, summary: impl Into<String>) -> Self {
        Self {
            kind,
            at,
            actor: actor.map(Profile::from),
            summary: summary.into(),
            body_html: None,
            reference: None,
        }
    }

    pub fn with_body(mut self, body_html: impl Into<String>) -> Self {
        self.body_html = Some(body_html.into());
        self
    }

    pub fn with_reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

/// Oldest first; entries at the same moment keep the order they were added in.
pub fn sorted(mut entries: Vec<TimelineEntry>) -> Vec<TimelineEntry> {
    entries.sort_by_key(|entry| entry.at);

    entries
}
