use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{CollaboratorRole, Repository, RepositoryCollaborator, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SaveCollaborator {
    #[transform(lowercase)]
    #[validate(required, max_length(39))]
    pub username: String,
    pub role: CollaboratorRole,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<SaveCollaborator>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;

    let Some(collaborator) = User::first_where(User::username.eq(&form.username)).await? else {
        invalid!(username => "No user has that username.");
    };
    if collaborator.id == repository.owner_id {
        invalid!(username => "The owner already has full access.");
    }

    let existing = RepositoryCollaborator::query()
        .filter(
            RepositoryCollaborator::repository_id.eq(repository.id)
                & RepositoryCollaborator::user_id.eq(collaborator.id),
        )
        .first()
        .await?;

    match existing {
        Some(mut row) => update!(row { role: form.role }).await?,
        None => {
            create!(RepositoryCollaborator {
                repository: &repository,
                user: &collaborator,
                role: form.role,
            })
            .await?;
        }
    }

    Ok(Redirect::back().with("status", "Collaborator saved."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, collaborator)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;

    let Some(row) = RepositoryCollaborator::query()
        .filter(RepositoryCollaborator::repository_id.eq(repository.id) & RepositoryCollaborator::id.eq(collaborator))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    row.delete().await?;

    Ok(Redirect::back().with("status", "Collaborator removed."))
}
