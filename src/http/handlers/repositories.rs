use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use std::time::Duration;

use crate::audit;
use crate::git::storage::RepositoryLock;
use crate::git::{self, engine};
use crate::http::handlers::profiles::Profile;
use crate::models::{
    LfsQuota, Organization, OrganizationMember, OrganizationRole, Owner, Repository, RepositoryFork, RepositoryRole,
    RepositoryStar, RepositoryTopic, RepositoryWatch, User, Visibility,
};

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
        .filter(
            Repository::owner_id.eq(user.id) & Repository::organization_id.is_null() & Repository::name.eq(&form.name),
        )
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
    let clone_path = format!("/{}/{}.git", owner.username(), repository.name);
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
    let topics = topics_for(&repository).await?;
    let forked_from = fork_source(&repository).await?;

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
            topics,
            forked_from,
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
    let topics = topics_for(&repository).await?;
    let is_owner = repository.role_for(Some(&user)).await? == Some(RepositoryRole::Owner);
    let mirror =
        crate::models::RepositoryMirror::first_where(crate::models::RepositoryMirror::repository_id.eq(repository.id))
            .await?
            .map(|row| crate::http::handlers::mirror::MirrorRow {
                source_path: row.source_path,
                last_synced_at: row.last_synced_at,
                last_error: row.last_error,
            });
    let deploy_keys: Vec<DeployKeyRow> = crate::models::RepositoryDeployKey::query()
        .filter(crate::models::RepositoryDeployKey::repository_id.eq(repository.id))
        .order_by(crate::models::RepositoryDeployKey::id)
        .get()
        .await?
        .into_iter()
        .map(|row| DeployKeyRow {
            id: row.id,
            title: row.title,
            fingerprint: row.fingerprint,
            can_write: row.can_write,
            last_used_at: row.last_used_at,
            created_at: row.created_at,
        })
        .collect();
    let lfs_usage_bytes = crate::lfs::usage_bytes(repository.id).await?;
    let lfs_quota_bytes = crate::lfs::quota_bytes(repository.id).await?;
    let mut organizations: Vec<String> = Vec::new();
    for member in OrganizationMember::query()
        .filter(OrganizationMember::user_id.eq(user.id) & OrganizationMember::role.eq(OrganizationRole::Owner))
        .get()
        .await?
    {
        if let Some(organization) = Organization::first_where(Organization::id.eq(member.organization_id)).await? {
            organizations.push(organization.slug);
        }
    }
    organizations.sort();

    Ok(inertia::render(
        "Repositories/Settings",
        props! {
            repository,
            owner => Profile::from(&owner),
            collaborators,
            branches,
            topics,
            is_owner,
            lfs_usage_bytes,
            lfs_quota_bytes,
            organizations,
            deploy_keys,
            mirror,
        },
    ))
}

#[derive(serde::Serialize)]
pub struct DeployKeyRow {
    pub id: u64,
    pub title: String,
    pub fingerprint: String,
    pub can_write: bool,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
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
    #[serde(default)]
    #[fill(skip)]
    pub topics: Option<Vec<String>>,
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

    if let Some(raw) = form.topics.as_deref() {
        replace_topics(&repository, raw).await?;
    }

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

#[laravel::input]
#[validate(authenticated)]
pub struct LfsQuotaInput {
    /// Quota in megabytes; leave blank for unlimited.
    #[serde(default)]
    pub quota_mb: Option<i64>,
}

/// `PATCH /{owner}/{repo}/lfs-quota`: sets (or clears) the repository's Git LFS storage quota.
pub async fn update_lfs_quota(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<LfsQuotaInput>,
) -> laravel::Result<Redirect> {
    let (repository, owner) = Repository::find_administered(&username, &name, &user).await?;
    if form.quota_mb.is_some_and(|mb| !(0..=1_048_576).contains(&mb)) {
        invalid!(quota_mb => "Use a quota between 0 and 1,048,576 MB (1 TB).");
    }
    let existing = LfsQuota::first_where(LfsQuota::repository_id.eq(repository.id)).await?;
    match form.quota_mb {
        Some(mb) => {
            let quota_bytes = mb.saturating_mul(1024 * 1024);
            match existing {
                Some(mut row) => {
                    update!(row {
                        quota_bytes: quota_bytes
                    })
                    .await?
                }
                None => {
                    create!(LfsQuota {
                        repository: &repository,
                        quota_bytes: quota_bytes,
                    })
                    .await?;
                }
            }
            audit::record(
                &user,
                "repository.lfs_quota_updated",
                format!(
                    "Set the LFS quota of {}/{} to {mb} MB",
                    owner.username(),
                    repository.name
                ),
            )
            .await?;
        }
        None => {
            if let Some(row) = existing {
                row.delete().await?;
                audit::record(
                    &user,
                    "repository.lfs_quota_updated",
                    format!("Removed the LFS quota of {}/{}", owner.username(), repository.name),
                )
                .await?;
            }
        }
    }

    Ok(Redirect::back().with("status", "LFS quota updated."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RenameRepository {
    #[transform(lowercase)]
    #[validate(required, min_length(1), max_length(100), regex(r"\A[a-z0-9][a-z0-9._-]*\z"))]
    pub name: String,
}

/// `PATCH /{owner}/{repo}/rename`: change the repository's name in place; storage is keyed by
/// ids so nothing moves on disk.
pub async fn rename(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<RenameRepository>,
) -> laravel::Result<Redirect> {
    let (mut repository, owner) = Repository::find_administered(&username, &name, &user).await?;
    if form.name.ends_with(".git") {
        invalid!(name => "Repository names can't end with `.git`.");
    }
    if form.name == repository.name {
        return Ok(redirect!(show, &owner.username(), &repository.name));
    }
    let duplicate = match repository.organization_id {
        Some(organization_id) => {
            Repository::query()
                .filter(Repository::organization_id.eq(organization_id) & Repository::name.eq(&form.name))
                .exists()
                .await?
        }
        None => {
            Repository::query()
                .filter(
                    Repository::owner_id.eq(repository.owner_id)
                        & Repository::organization_id.is_null()
                        & Repository::name.eq(&form.name),
                )
                .exists()
                .await?
        }
    };
    if duplicate {
        invalid!(name => "You already have a repository with that name.");
    }

    let previous = repository.name.clone();
    update!(repository {
        name: form.name.clone()
    })
    .await?;
    audit::record(
        &user,
        "repository.renamed",
        format!("Renamed {}/{} to {}", owner.username(), previous, repository.name),
    )
    .await?;

    Ok(redirect!(show, &owner.username(), &repository.name))
}

/// `POST /{owner}/{repo}/fork`: copy the repository into the signed-in user's account.
pub async fn fork(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let (source, _owner) = Repository::find_visible(&username, &name, Some(&user)).await?;
    if Repository::query()
        .filter(
            Repository::owner_id.eq(user.id)
                & Repository::organization_id.is_null()
                & Repository::name.eq(&source.name),
        )
        .exists()
        .await?
    {
        invalid!(name => "You already have a repository with that name.");
    }

    let fork = create!(Repository {
        owner: &user,
        name: &source.name,
        description: source.description.clone(),
        visibility: source.visibility,
        default_branch: source.default_branch.clone(),
        archived_at: None,
        pushed_at: None,
    })
    .await?;
    match create!(RepositoryFork {
        repository: &fork,
        source_repository_id: Some(source.id),
    })
    .await
    {
        Ok(_) => {}
        Err(error) => {
            let _ = fork.delete().await;
            return Err(error);
        }
    }

    let root = git::storage::root();
    let (from_owner, from_id, to_owner, to_id) = (source.owner_id, source.id, user.id, fork.id);
    if let Err(error) =
        git::blocking(move || engine::copy_repository(&root, from_owner, from_id, to_owner, to_id)).await
    {
        let _ = fork.delete().await;
        return Err(error.into());
    }

    Ok(redirect!(show, &user.username, &fork.name))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TransferRepository {
    pub username: Option<String>,
    pub organization: Option<String>,
}

/// `POST /{owner}/{repo}/transfer`: hand ownership to another user (the storage directory moves
/// to the new owner's namespace under the repository lock) or to an organization the caller owns
/// (ownership becomes the organization; storage stays put). Only the repository's user owner may
/// transfer, so organization repositories cannot be moved by this endpoint.
pub async fn transfer(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<TransferRepository>,
) -> laravel::Result<Redirect> {
    let Some((mut repository, _owner)) = Repository::lookup(&username, &name).await? else {
        laravel::abort!(404);
    };
    if repository.role_for(Some(&user)).await? != Some(RepositoryRole::Owner) {
        laravel::abort!(403);
    }
    match (form.username.as_deref(), form.organization.as_deref()) {
        (Some(username), None) => {
            let wanted = username.trim().to_lowercase();
            let Some(target) = User::first_where(User::username.eq(&wanted)).await? else {
                invalid!(username => "There is no user with that username.");
            };
            if target.id == user.id {
                invalid!(username => "This repository already belongs to you.");
            }
            if target.is_suspended() {
                invalid!(username => "That account is suspended.");
            }
            if Repository::query()
                .filter(
                    Repository::owner_id.eq(target.id)
                        & Repository::organization_id.is_null()
                        & Repository::name.eq(&repository.name),
                )
                .exists()
                .await?
            {
                invalid!(username => format!("{} already has a repository named {}.", target.username, repository.name));
            }

            let root = git::storage::root();
            let (from_owner, to_owner, repository_id) = (repository.owner_id, target.id, repository.id);
            git::blocking(move || {
                let _lock = RepositoryLock::acquire(&root, from_owner, repository_id, Duration::from_secs(10))?;
                engine::move_repository(&root, from_owner, repository_id, to_owner)
            })
            .await?;
            let previous_owner = user.username.clone();
            let repository_name = repository.name.clone();
            update!(repository { owner_id: target.id }).await?;
            audit::record(
                &user,
                "repository.transferred",
                format!("Transferred {previous_owner}/{repository_name} to {}", target.username),
            )
            .await?;

            Ok(redirect!(show, &target.username, &repository.name))
        }
        (None, Some(slug)) => {
            let wanted = slug.trim().to_lowercase();
            let Some(organization) = Organization::first_where(Organization::slug.eq(&wanted)).await? else {
                invalid!(organization => "There is no organization with that slug.");
            };
            let is_owner = OrganizationMember::query()
                .filter(
                    OrganizationMember::organization_id.eq(organization.id)
                        & OrganizationMember::user_id.eq(user.id)
                        & OrganizationMember::role.eq(OrganizationRole::Owner),
                )
                .exists()
                .await?;
            if !is_owner {
                laravel::abort!(403);
            }
            if repository.organization_id == Some(organization.id) {
                invalid!(organization => "The repository already belongs to that organization.");
            }
            if Repository::query()
                .filter(Repository::organization_id.eq(organization.id) & Repository::name.eq(&repository.name))
                .exists()
                .await?
            {
                invalid!(organization => format!("{} already has a repository named {}.", organization.slug, repository.name));
            }
            let previous_owner = user.username.clone();
            let repository_name = repository.name.clone();
            let organization_slug = organization.slug.clone();
            update!(repository {
                organization_id: Some(organization.id)
            })
            .await?;
            audit::record(
                &user,
                "repository.transferred",
                format!("Transferred {previous_owner}/{repository_name} to {organization_slug}/{repository_name}"),
            )
            .await?;

            Ok(redirect!(show, &organization_slug, &repository.name))
        }
        _ => invalid!(username => "Enter either a username or an organization slug, not both."),
    }
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let (repository, owner) = Repository::find_administered(&username, &name, &user).await?;
    let root = git::storage::root();
    let owner_id = repository.owner_id;
    let repository_id = repository.id;

    let summary = format!("Deleted {}/{}", owner.username(), repository.name);
    repository.delete().await?;
    git::blocking(move || {
        engine::remove(&root, owner_id, repository_id)?;
        crate::git::lfs::remove(&root, repository_id)
    })
    .await?;
    audit::record(&user, "repository.deleted", summary).await?;

    Ok(redirect!(super::dashboard::show))
}

#[derive(serde::Serialize)]
pub struct ForkSource {
    pub owner: Profile,
    pub name: String,
    pub url: String,
}

async fn fork_source(repository: &Repository) -> laravel::Result<Option<ForkSource>> {
    let fork = RepositoryFork::query()
        .filter(RepositoryFork::repository_id.eq(repository.id))
        .with(RepositoryFork::source_repository)
        .first()
        .await?;
    let Some(source) = fork
        .and_then(|fork| fork.source_repository.try_loaded().cloned())
        .flatten()
    else {
        return Ok(None);
    };
    let owner = match source.organization_id {
        Some(organization_id) => {
            let Some(organization) = Organization::first_where(Organization::id.eq(organization_id)).await? else {
                return Ok(None);
            };
            Owner::Organization(organization)
        }
        None => {
            let Some(user) = User::first_where(User::id.eq(source.owner_id)).await? else {
                return Ok(None);
            };
            Owner::User(user)
        }
    };

    Ok(Some(ForkSource {
        url: format!("/{}/{}", owner.username(), source.name),
        owner: Profile::from(&owner),
        name: source.name.clone(),
    }))
}

async fn topics_for(repository: &Repository) -> laravel::Result<Vec<String>> {
    Ok(RepositoryTopic::query()
        .filter(RepositoryTopic::repository_id.eq(repository.id))
        .order_by(RepositoryTopic::name)
        .get()
        .await?
        .into_iter()
        .map(|topic| topic.name)
        .collect())
}

const MAX_TOPICS: usize = 20;

fn parse_topics(raw: &[String]) -> laravel::Result<Vec<String>> {
    let mut topics: Vec<String> = Vec::new();
    for candidate in raw {
        let topic = candidate.trim().to_ascii_lowercase();
        if topic.is_empty() {
            continue;
        }
        let valid = topic.len() <= 35
            && topic.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            && topic
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !valid {
            invalid!(topics => format!("`{topic}` isn't a valid topic (lowercase letters, digits and `-`, at most 35 characters)."));
        }
        if !topics.contains(&topic) {
            topics.push(topic);
        }
    }
    if topics.len() > MAX_TOPICS {
        invalid!(topics => "Use at most 20 topics.");
    }

    Ok(topics)
}

async fn replace_topics(repository: &Repository, raw: &[String]) -> laravel::Result<()> {
    let topics = parse_topics(raw)?;
    let existing = RepositoryTopic::query()
        .filter(RepositoryTopic::repository_id.eq(repository.id))
        .get()
        .await?;
    for row in existing {
        row.delete().await?;
    }
    for name in topics {
        create!(RepositoryTopic {
            repository: repository,
            name: &name,
        })
        .await?;
    }

    Ok(())
}
