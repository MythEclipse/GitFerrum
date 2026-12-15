use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Issue, Label, Milestone, RepositoryCollaborator, User};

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
    pub owner_id: u64,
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

    /// Resolves `owner/repository` from the URL against trusted database rows. Returns the
    /// repository and its owner, or `None` when either doesn't exist.
    pub async fn lookup(owner: &str, name: &str) -> laravel::Result<Option<(Repository, User)>> {
        let Some(owner) = User::first_where(User::username.eq(owner)).await? else {
            return Ok(None);
        };

        let repository = Repository::query()
            .filter(Repository::owner_id.eq(owner.id) & Repository::name.eq(name))
            .first()
            .await?;

        Ok(repository.map(|repository| (repository, owner)))
    }

    /// The caller's role on this repository, including the implicit `Read` that a public
    /// repository grants to everyone. Suspended accounts have no role at all.
    pub async fn role_for(&self, user: Option<&User>) -> laravel::Result<Option<RepositoryRole>> {
        let Some(user) = user.filter(|user| !user.is_suspended()) else {
            return Ok((self.visibility == Visibility::Public).then_some(RepositoryRole::Read));
        };

        if user.id == self.owner_id {
            return Ok(Some(RepositoryRole::Owner));
        }

        let role = RepositoryCollaborator::query()
            .filter(RepositoryCollaborator::repository_id.eq(self.id) & RepositoryCollaborator::user_id.eq(user.id))
            .value(RepositoryCollaborator::role)
            .await?;

        if let Some(role) = role {
            return Ok(Some(role.into()));
        }

        Ok((self.visibility == Visibility::Public).then_some(RepositoryRole::Read))
    }

    /// Resolves the route's owner/name pair and verifies the caller may see the repository.
    /// Private repositories answer `404` to users without access so their existence stays hidden.
    pub async fn find_visible(owner: &str, name: &str, user: Option<&User>) -> laravel::Result<(Repository, User)> {
        let Some((repository, owner)) = Self::lookup(owner, name).await? else {
            laravel::abort!(404);
        };
        RepositoryPolicy::view(user, &repository).await?.authorize()?;

        Ok((repository, owner))
    }

    /// Resolves the route's owner/name pair and verifies the caller may change its settings.
    pub async fn find_administered(owner: &str, name: &str, user: &User) -> laravel::Result<(Repository, User)> {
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
