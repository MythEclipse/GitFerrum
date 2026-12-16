use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Repository, RepositoryDeployKey, SshKey, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewDeployKey {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(16384))]
    pub public_key: String,
    #[serde(default)]
    pub can_write: bool,
}

/// `POST /{owner}/{repo}/deploy-keys`: repository administrators attach an SSH public key to the
/// repository (read-only unless `can_write` is set).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<NewDeployKey>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;
    let key = match SshKey::parse_public_key(&form.public_key) {
        Ok(key) => key,
        Err(message) => invalid!(public_key => message),
    };
    if RepositoryDeployKey::query()
        .filter(RepositoryDeployKey::fingerprint.eq(&key.fingerprint))
        .exists()
        .await?
    {
        invalid!(public_key => "That deploy key is already registered.");
    }
    let normalized = form.public_key.trim().to_owned();
    create!(RepositoryDeployKey {
        repository: &repository,
        title: &form.title,
        fingerprint: key.fingerprint,
        public_key: normalized,
        can_write: form.can_write,
        created_by_id: Some(user.id),
        last_used_at: None,
    })
    .await?;

    Ok(Redirect::back().with("status", "Deploy key added."))
}

/// `DELETE /{owner}/{repo}/deploy-keys/{deploy_key}`: repository administrators remove a deploy
/// key.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, deploy_key)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;
    let Some(row) = RepositoryDeployKey::first_where(
        RepositoryDeployKey::id.eq(deploy_key) & RepositoryDeployKey::repository_id.eq(repository.id),
    )
    .await?
    else {
        laravel::abort!(404);
    };
    row.delete().await?;

    Ok(Redirect::back().with("status", "Deploy key removed."))
}
