use laravel::auth::Auth;

use crate::models::{Repository, RepositoryCollaborator, RepositoryRole, User};

/// The caller's relationship to a repository named in the URL: the repository, its owner, the
/// signed-in user (if any), and their role. Users who can't see the repository get a `404`.
pub struct Access {
    pub repository: Repository,
    pub owner: User,
    pub user: Option<User>,
    pub role: Option<RepositoryRole>,
}

impl Access {
    pub async fn load(auth: &Auth<User>, username: &str, name: &str) -> laravel::Result<Self> {
        Self::load_for(auth.user().await?, username, name).await
    }

    pub async fn load_for(
        user: Option<User>,
        username: &str,
        name: &str,
    ) -> laravel::Result<Self> {
        let (repository, owner) = Repository::find_visible(username, name, user.as_ref()).await?;
        let role = repository.role_for(user.as_ref()).await?;

        Ok(Self {
            repository,
            owner,
            user,
            role,
        })
    }

    /// The signed-in user on handlers that require one.
    pub fn signed_in(&self) -> &User {
        self.user
            .as_ref()
            .expect("the route requires a signed-in user")
    }

    pub fn can_write(&self) -> bool {
        self.role
            .is_some_and(|role| role >= RepositoryRole::Write)
    }

    pub fn can_administer(&self) -> bool {
        self.role
            .is_some_and(|role| role >= RepositoryRole::Admin)
    }

    /// Users who can be assigned to issues or mention: the owner and the collaborators.
    pub async fn assignable_users(&self) -> laravel::Result<Vec<User>> {
        let mut users = vec![self.owner.clone()];
        let collaborators = RepositoryCollaborator::query()
            .filter(RepositoryCollaborator::repository_id.eq(self.repository.id))
            .with(RepositoryCollaborator::user)
            .order_by(RepositoryCollaborator::id)
            .get()
            .await?;
        for row in collaborators {
            if let Some(user) = row.user.try_loaded() {
                users.push(user.clone());
            }
        }
        users.sort_by(|a, b| a.username.cmp(&b.username));
        users.dedup_by(|a, b| a.id == b.id);

        Ok(users)
    }
}
