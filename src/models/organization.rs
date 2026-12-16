use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

/// What an organization member may do: owners edit the organization, manage members and (later)
/// administer organization repositories; members only belong to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum OrganizationRole {
    Owner,
    Member,
}

impl OrganizationRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Owner => "Owner",
            Self::Member => "Member",
        }
    }
}

/// An organization account: a slug (used in URLs), display name, description and avatar URL.
/// Its members live in `organization_members`.
#[model]
pub struct Organization {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub avatar_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One user's membership in an organization and the role they hold there.
#[model]
pub struct OrganizationMember {
    pub id: u64,
    pub organization_id: u64,
    pub user_id: u64,
    pub role: OrganizationRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// Derives an organization slug from a display name: lowercase ASCII letters and digits, single
/// hyphens between runs, at most 80 characters. Returns an empty string when nothing usable is
/// left (callers treat that as an invalid name).
pub fn slugify(name: &str) -> String {
    let mut slug = String::new();
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let trimmed = slug.trim_matches('-');
    trimmed
        .chars()
        .take(80)
        .collect::<String>()
        .trim_end_matches('-')
        .to_owned()
}
