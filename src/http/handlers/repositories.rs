use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::git::{self, engine};
use crate::http::handlers::profiles::Profile;
use crate::models::{Repository, RepositoryRole, RepositoryStar, RepositoryWatch, User, Visibility};

#[laravel::input(fills = Repository)]
#[validate(authenticated)]
pub struct NewRepository {
    #[transform(lowercase)]
    #[validate(required, min_length(1), max_length(100), regex(r"\A[a-z0-9][a-z0-9._-]*\z"))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
    pub visibility: Visibility,
}

pub async fn create(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render("Repositories/Create", props! { owner => Profile::from(&user) })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewRepository>,
) -> laravel::Result<Redirect> {
    if form.name.ends_with(".git") {
        invalid!(name => "Repository names can't end with `.git`.");
    }

    if Repository::query()
        .filter(Repository::owner_id.eq(user.id) & Repository::name.eq(&form.name))
        .exists()
        .await?
    {
        invalid!(name => "You already have a repository with that name.");
    }

    let repository = create!(Repository {
        owner: &user,
        name: &form.name,
        description: form.description.clone(),
        visibility: form.visibility,
        default_branch: "main",
        archived_at: None,
        pushed_at: None,
    })
    .await?;

    let root = git::storage::root();
    let owner_id = user.id;
    let repository_id = repository.id;
    if let Err(error) = git::blocking(move || engine::init_bare(&root, owner_id, repository_id)).await {
        let _ = repository.delete().await;

        return Err(error.into());
    }

    Ok(redirect!(super::repositories::show, &user.username, &repository.name))
}

pub async fn show(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let user = auth.user().await?;
    let (repository, owner) = Repository::find_visible(&username, &name, user.as_ref()).await?;
    let role = repository.role_for(user.as_ref()).await?;
    let can_admin = role.is_some_and(|role| role >= RepositoryRole::Admin);
    let can_write = role.is_some_and(|role| role >= RepositoryRole::Write);

    let snapshot = load_snapshot(&repository).await?;
    let clone_path = format!("/{}/{}.git", owner.username, repository.name);
    let stars = RepositoryStar::query()
        .filter(RepositoryStar::repository_id.eq(repository.id))
        .count()
        .await?;
    let starred = match &user {
        Some(user) => {
            RepositoryStar::query()
                .filter(RepositoryStar::user_id.eq(user.id) & RepositoryStar::repository_id.eq(repository.id))
                .exists()
                .await?
        }
        None => false,
    };
    let watching = match &user {
        Some(user) => {
            RepositoryWatch::query()
                .filter(RepositoryWatch::user_id.eq(user.id) & RepositoryWatch::repository_id.eq(repository.id))
                .exists()
                .await?
        }
        None => false,
    };

    Ok(inertia::render(
        "Repositories/Show",
        props! {
            repository,
            owner => Profile::from(&owner),
            snapshot,
            can_admin,
            can_write,
            clone_path,
            stars,
            starred,
            watching,
        },
    ))
}

async fn load_snapshot(repository: &Repository) -> laravel::Result<git::summary::Snapshot> {
    let root = git::storage::root();
    let owner_id = repository.owner_id;
    let repository_id = repository.id;
    let default_branch = repository.default_branch.clone();

    Ok(git::blocking(move || git::summary::snapshot(&root, owner_id, repository_id, &default_branch)).await?)
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let (repository, owner) = Repository::find_administered(&username, &name, &user).await?;

    let collaborators = crate::models::RepositoryCollaborator::query()
        .filter(crate::models::RepositoryCollaborator::repository_id.eq(repository.id))
        .with(crate::models::RepositoryCollaborator::user)
        .order_by(crate::models::RepositoryCollaborator::id)
        .get()
        .await?
        .into_iter()
        .filter_map(|row| {
            let user = row.user.try_loaded()?;
            Some(CollaboratorRow {
                id: row.id,
                username: user.username.clone(),
                name: user.name.clone(),
                role: row.role,
            })
        })
        .collect::<Vec<_>>();
    let branches = load_snapshot(&repository).await?.branches;

    Ok(inertia::render(
        "Repositories/Settings",
        props! {
            repository,
            owner => Profile::from(&owner),
            collaborators,
            branches,
        },
    ))
}

#[derive(serde::Serialize)]
pub struct CollaboratorRow {
    pub id: u64,
    pub username: String,
    pub name: String,
    pub role: crate::models::CollaboratorRole,
}

#[laravel::input(fills = Repository)]
#[validate(authenticated)]
pub struct UpdateRepository {
    #[validate(max_length(1000))]
    pub description: Option<String>,
    pub visibility: Visibility,
    #[validate(required, max_length(255))]
    pub default_branch: String,
    #[serde(default)]
    #[fill(skip)]
    pub archived: bool,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<UpdateRepository>,
) -> laravel::Result<Redirect> {
    let (mut repository, _owner) = Repository::find_administered(&username, &name, &user).await?;

    let old_default = repository.default_branch.clone();
    let old_archived = repository.archived_at;

    if form.default_branch != old_default {
        let exists = default_branch_exists(&repository, &form.default_branch).await?;
        if !exists {
            invalid!(default_branch => "That branch doesn't exist in this repository.");
        }
    }

    let archived_at: Option<Timestamp> = match (old_archived, form.archived) {
        (None, true) => Some(laravel::now().into()),
        (Some(_), false) => None,
        (previous, _) => previous,
    };

    update!(repository {
        description: form.description.clone(),
        visibility: form.visibility,
        default_branch: form.default_branch.clone(),
        archived_at,
    })
    .await?;

    if form.default_branch != old_default {
        let root = git::storage::root();
        let owner_id = repository.owner_id;
        let repository_id = repository.id;
        let branch = form.default_branch.clone();
        git::blocking(move || {
            let repo = engine::open(&root, owner_id, repository_id)?;
            engine::set_head(&repo, &branch)
        })
        .await?;
    }

    Ok(Redirect::back().with("status", "Repository settings saved."))
}

async fn default_branch_exists(repository: &Repository, branch: &str) -> laravel::Result<bool> {
    let root = git::storage::root();
    let owner_id = repository.owner_id;
    let repository_id = repository.id;
    let branch = branch.to_owned();

    Ok(git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let branches = engine::branches(&repo)?;

        Ok(branches.is_empty() || branches.iter().any(|reference| reference.short_name == branch))
    })
    .await?)
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let (repository, _owner) = Repository::find_administered(&username, &name, &user).await?;
    let root = git::storage::root();
    let owner_id = repository.owner_id;
    let repository_id = repository.id;

    repository.delete().await?;
    git::blocking(move || engine::remove(&root, owner_id, repository_id)).await?;

    Ok(redirect!(super::dashboard::show))
}
