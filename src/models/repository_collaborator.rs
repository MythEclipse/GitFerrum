use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Repository, RepositoryRole, User};

/// The role a collaborator holds. Owners get their role from repository ownership, so it isn't
/// stored in this table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum CollaboratorRole {
    Read,
    Write,
    Admin,
}

impl CollaboratorRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Read => "Read",
            Self::Write => "Write",
            Self::Admin => "Admin",
        }
    }
}

impl From<CollaboratorRole> for RepositoryRole {
    fn from(role: CollaboratorRole) -> Self {
        match role {
            CollaboratorRole::Read => RepositoryRole::Read,
            CollaboratorRole::Write => RepositoryRole::Write,
            CollaboratorRole::Admin => RepositoryRole::Admin,
        }
    }
}

#[model]
pub struct RepositoryCollaborator {
    pub id: u64,
    pub repository_id: u64,
    pub user_id: u64,
    pub role: CollaboratorRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(RepositoryCollaborator)]
pub struct RepositoryCollaboratorFactory;

impl RepositoryCollaboratorFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<RepositoryCollaborator> {
        create!(RepositoryCollaborator {
            repository: Repository::factory(),
            user: User::factory(),
            role: CollaboratorRole::Read,
        })
    }

    pub fn role(self, role: CollaboratorRole) -> Self {
        self.state(move |collaborator, _| collaborator.role(role))
    }
}
