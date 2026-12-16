use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::profiles::Profile;
use crate::models::User;
use crate::reactions::ReactionChip;

/// One rendered comment as the issue and pull request pages hand it to React.
#[derive(Serialize)]
pub struct CommentView {
    pub id: u64,
    pub author: Profile,
    pub body_html: String,
    pub created_at: Timestamp,
    pub can_delete: bool,
    pub reactions: Vec<ReactionChip>,
}

impl CommentView {
    pub fn new(
        id: u64,
        author: &User,
        body_html: String,
        created_at: Timestamp,
        can_delete: bool,
        reactions: Vec<ReactionChip>,
    ) -> Self {
        Self {
            id,
            author: Profile::from(author),
            body_html,
            created_at,
            can_delete,
            reactions,
        }
    }
}
