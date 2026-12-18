use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    Issue, Label, Milestone, Organization, OrganizationMember, OrganizationRole, Owner, RepositoryCollaborator,
    TeamMember, TeamRepository, User,
};

/// Who may see a repository. `Internal` is reserved for organization membership, which arrives
/// with organizations; registrations and settings only accept `public` and `private` today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Public,
    Private,
}

impl Visibility {
    pub fn label(self) -> &'static str {
        match self {
            Self::Public => "Public",
            Self::Private => "Private",
        }
    }
}

/// The access a user has to a repository, ordered from least to most privileged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RepositoryRole {
    Read,
    Write,
    Admin,
    Owner,
}

#[model]
pub struct Repository {
    pub id: u64,
    /// The user whose storage namespace holds the bare repository. For organization
    /// repositories this is the member who created it; ownership comes from `organization_id`.
    pub owner_id: u64,
    /// Set when an organization owns the repository instead of the `owner_id` user.
    pub organization_id: Option<u64>,
    pub name: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    pub default_branch: String,
    pub archived_at: Option<Timestamp>,
    pub pushed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[belongs_to]
    pub organization: BelongsTo<Option<Organization>>,
    #[has_many]
    pub issues: HasMany<Issue>,
    #[has_many]
    pub labels: HasMany<Label>,
    #[has_many]
    pub milestones: HasMany<Milestone>,
}

impl Repository {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }

    /// Resolves `owner/repository` from the URL against trusted database rows. The owner segment
    /// is a user account when one has that username, otherwise an organization slug. Repository
    /// names are stored lowercase but matched case-insensitively, as GitHub URLs are (so
    /// `/mimin/NodeBB` reaches the `nodebb` repository). Returns the repository and its owner,
    /// or `None` when either doesn't exist.
    pub async fn lookup(owner: &str, name: &str) -> laravel::Result<Option<(Repository, Owner)>> {
        let name = name.to_lowercase();
        if let Some(user) = User::first_where(User::username.eq(owner)).await? {
            let repository = Repository::query()
                .filter(
                    Repository::owner_id.eq(user.id)
                        & Repository::organization_id.is_null()
                        & Repository::name.eq(&name),
                )
                .first()
                .await?;

            return Ok(repository.map(|repository| (repository, Owner::User(user))));
        }
        let Some(organization) = Organization::first_where(Organization::slug.eq(owner)).await? else {
            return Ok(None);
        };
        let repository = Repository::query()
            .filter(Repository::organization_id.eq(organization.id) & Repository::name.eq(&name))
            .first()
            .await?;

        Ok(repository.map(|repository| (repository, Owner::Organization(organization))))
    }

    /// The caller's role on this repository, including the implicit `Read` that a public
    /// repository grants to everyone. Suspended accounts have no role at all.
    pub async fn role_for(&self, user: Option<&User>) -> laravel::Result<Option<RepositoryRole>> {
        let Some(user) = user.filter(|user| !user.is_suspended()) else {
            return Ok((self.visibility == Visibility::Public).then_some(RepositoryRole::Read));
        };

        if self.organization_id.is_none() && user.id == self.owner_id {
            return Ok(Some(RepositoryRole::Owner));
        }
        if let Some(organization_id) = self.organization_id {
            let organization_role = OrganizationMember::query()
                .filter(
                    OrganizationMember::organization_id.eq(organization_id) & OrganizationMember::user_id.eq(user.id),
                )
                .value(OrganizationMember::role)
                .await?;
            if organization_role == Some(OrganizationRole::Owner) {
                return Ok(Some(RepositoryRole::Admin));
            }
        }

        let collaborator_role = RepositoryCollaborator::query()
            .filter(RepositoryCollaborator::repository_id.eq(self.id) & RepositoryCollaborator::user_id.eq(user.id))
            .value(RepositoryCollaborator::role)
            .await?;
        let team_role = self.team_role_for(user).await?;
        let granted = match (collaborator_role, team_role) {
            (Some(left), Some(right)) => Some(if RepositoryRole::from(left) >= RepositoryRole::from(right) {
                RepositoryRole::from(left)
            } else {
                RepositoryRole::from(right)
            }),
            (Some(role), None) | (None, Some(role)) => Some(role.into()),
            (None, None) => None,
        };
        if let Some(role) = granted {
            return Ok(Some(role));
        }

        Ok((self.visibility == Visibility::Public).then_some(RepositoryRole::Read))
    }

    /// The highest role granted to `user` on this repository through any team they belong to.
    async fn team_role_for(&self, user: &User) -> laravel::Result<Option<crate::models::CollaboratorRole>> {
        let grants = TeamRepository::query()
            .filter(TeamRepository::repository_id.eq(self.id))
            .get()
            .await?;
        if grants.is_empty() {
            return Ok(None);
        }
        let team_ids: Vec<u64> = grants.iter().map(|grant| grant.team_id).collect();
        let membership = TeamMember::query()
            .filter(TeamMember::user_id.eq(user.id) & TeamMember::team_id.is_in(&team_ids))
            .get()
            .await?;
        let mut best: Option<crate::models::CollaboratorRole> = None;
        for grant in grants {
            if !membership.iter().any(|member| member.team_id == grant.team_id) {
                continue;
            }
            let role = grant.role;
            if best.is_none_or(|current| RepositoryRole::from(role) > RepositoryRole::from(current)) {
                best = Some(role);
            }
        }

        Ok(best)
    }

    /// Resolves the route's owner/name pair and verifies the caller may see the repository.
    /// Private repositories answer `404` to users without access so their existence stays hidden.
    pub async fn find_visible(owner: &str, name: &str, user: Option<&User>) -> laravel::Result<(Repository, Owner)> {
        let Some((repository, owner)) = Self::lookup(owner, name).await? else {
            laravel::abort!(404);
        };
        RepositoryPolicy::view(user, &repository).await?.authorize()?;

        Ok((repository, owner))
    }

    /// Resolves the route's owner/name pair and verifies the caller may change its settings.
    pub async fn find_administered(owner: &str, name: &str, user: &User) -> laravel::Result<(Repository, Owner)> {
        let Some((repository, owner)) = Self::lookup(owner, name).await? else {
            laravel::abort!(404);
        };
        RepositoryPolicy::update(user, &repository).await?.authorize()?;

        Ok((repository, owner))
    }

    /// Whether `user` is allowed to read the repository, resolving the role in one query.
    pub async fn can_read(&self, user: Option<&User>) -> laravel::Result<bool> {
        Ok(self.role_for(user).await?.is_some())
    }

    pub async fn can_write(&self, user: Option<&User>) -> laravel::Result<bool> {
        Ok(self
            .role_for(user)
            .await?
            .is_some_and(|role| role >= RepositoryRole::Write))
    }

    pub async fn can_administer(&self, user: Option<&User>) -> laravel::Result<bool> {
        Ok(self
            .role_for(user)
            .await?
            .is_some_and(|role| role >= RepositoryRole::Admin))
    }
}

pub struct RepositoryPolicy;

#[policy]
impl RepositoryPolicy {
    /// Private repositories answer `404` to anyone who can't see them, so their existence isn't
    /// disclosed.
    pub async fn view(user: Option<&User>, repository: &Repository) -> laravel::Result<Access> {
        Ok(if repository.can_read(user).await? {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }

    pub async fn update(user: &User, repository: &Repository) -> laravel::Result<Access> {
        Ok(if repository.can_administer(Some(user)).await? {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }

    pub async fn delete(user: &User, repository: &Repository) -> laravel::Result<Access> {
        Ok(if repository.can_administer(Some(user)).await? {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }

    pub async fn push(user: &User, repository: &Repository) -> laravel::Result<Access> {
        Ok(if repository.can_write(Some(user)).await? {
            Access::allow()
        } else {
            Access::deny("You do not have write access to this repository.")
        })
    }
}

#[factory(Repository)]
pub struct RepositoryFactory;

impl RepositoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Repository> {
        create!(Repository {
            owner: User::factory(),
            name: fake.unique().slug(),
            description: Some(fake.sentence()),
            visibility: Visibility::Public,
            default_branch: "main".to_owned(),
            archived_at: None,
            pushed_at: None,
        })
    }

    pub fn private(self) -> Self {
        self.state(|repository, _| repository.visibility(Visibility::Private))
    }

    pub fn archived(self) -> Self {
        self.state(|repository, _| repository.archived_at(laravel::now()))
    }
}
