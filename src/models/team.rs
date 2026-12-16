use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{CollaboratorRole, Organization, Repository, User};

/// A team member's role inside the team: maintainers manage membership, members only belong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum TeamRole {
    Maintainer,
    Member,
}

impl TeamRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Maintainer => "Maintainer",
            Self::Member => "Member",
        }
    }
}

/// A named group of organization members. Team repository grants give every team member the
/// granted role on the repository.
#[model]
pub struct Team {
    pub id: u64,
    pub organization_id: u64,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

#[model]
pub struct TeamMember {
    pub id: u64,
    pub team_id: u64,
    pub user_id: u64,
    pub role: TeamRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Team>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// The access a team grants on one repository.
#[model]
pub struct TeamRepository {
    pub id: u64,
    pub team_id: u64,
    pub repository_id: u64,
    pub role: CollaboratorRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub team: BelongsTo<Team>,
    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}
