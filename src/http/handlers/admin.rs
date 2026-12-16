use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::audit;
use crate::git;
use crate::http::handlers::profiles::Profile;
use crate::models::{AuditLog, Issue, PullRequest, Repository, User, Visibility};

const RECENT_AUDIT: u64 = 10;
const LIST_LIMIT: u64 = 100;

#[derive(Serialize)]
pub struct AuditRow {
    pub id: u64,
    pub actor: Option<Profile>,
    pub action: String,
    pub summary: String,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct AdminUserRow {
    pub id: u64,
    pub username: String,
    pub name: String,
    pub email: String,
    pub is_admin: bool,
    pub suspended: bool,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct AdminRepositoryRow {
    pub id: u64,
    pub owner: String,
    pub name: String,
    pub visibility: Visibility,
    pub archived: bool,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct AdminCounts {
    pub users: u64,
    pub suspended_users: u64,
    pub repositories: u64,
    pub issues: u64,
    pub pull_requests: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SetAdmin {
    pub admin: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let counts = AdminCounts {
        users: User::query().count().await?,
        suspended_users: User::query()
            .get()
            .await?
            .into_iter()
            .filter(|row| row.is_suspended())
            .count() as u64,
        repositories: Repository::query().count().await?,
        issues: Issue::query().count().await?,
        pull_requests: PullRequest::query().count().await?,
    };

    Ok(inertia::render(
        "Admin/Index",
        props! { counts, audit => recent_audit(RECENT_AUDIT).await?, },
    ))
}

pub async fn users(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let rows: Vec<AdminUserRow> = User::query()
        .order_by(User::id.desc())
        .limit(LIST_LIMIT)
        .get()
        .await?
        .into_iter()
        .map(|row| {
            let suspended = row.is_suspended();
            AdminUserRow {
                id: row.id,
                username: row.username,
                name: row.name,
                email: row.email,
                is_admin: row.is_admin,
                suspended,
                created_at: row.created_at,
            }
        })
        .collect();

    Ok(inertia::render(
        "Admin/Users",
        props! { users => rows, self_id => user.id },
    ))
}

pub async fn suspend(
    Authenticated(user): Authenticated<User>,
    Params((target,)): Params<(u64,)>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user)?;
    let mut row = find_user(target).await?;
    if row.id == user.id {
        invalid!(user => "You can't suspend your own account.");
    }
    if !row.is_suspended() {
        let now: Timestamp = laravel::now().into();
        let username = row.username.clone();
        update!(row {
            suspended_at: Some(now)
        })
        .await?;
        audit::record(&user, "user.suspended", format!("Suspended {username}")).await?;
    }

    Ok(Redirect::back().with("status", "User suspended."))
}

pub async fn unsuspend(
    Authenticated(user): Authenticated<User>,
    Params((target,)): Params<(u64,)>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user)?;
    let mut row = find_user(target).await?;
    if row.is_suspended() {
        let username = row.username.clone();
        update!(row { suspended_at: None }).await?;
        audit::record(&user, "user.unsuspended", format!("Unsuspended {username}")).await?;
    }

    Ok(Redirect::back().with("status", "User unsuspended."))
}

pub async fn set_admin(
    Authenticated(user): Authenticated<User>,
    Params((target,)): Params<(u64,)>,
    Valid(form): Valid<SetAdmin>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user)?;
    let mut row = find_user(target).await?;
    if row.id == user.id && !form.admin {
        invalid!(admin => "You can't remove your own admin access.");
    }
    if row.is_admin != form.admin {
        let username = row.username.clone();
        update!(row { is_admin: form.admin }).await?;
        let action = if form.admin { "user.promoted" } else { "user.demoted" };
        let verb = if form.admin { "Promoted" } else { "Demoted" };
        audit::record(&user, action, format!("{verb} {username}")).await?;
    }

    Ok(Redirect::back().with("status", "Admin access updated."))
}

pub async fn repositories(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let rows: Vec<AdminRepositoryRow> = Repository::query()
        .with(Repository::owner)
        .order_by(Repository::id.desc())
        .limit(LIST_LIMIT)
        .get()
        .await?
        .into_iter()
        .map(|repository| AdminRepositoryRow {
            id: repository.id,
            owner: repository
                .owner
                .try_loaded()
                .map(|owner| owner.username.clone())
                .unwrap_or_default(),
            name: repository.name,
            visibility: repository.visibility,
            archived: repository.archived_at.is_some(),
            created_at: repository.created_at,
        })
        .collect();

    Ok(inertia::render("Admin/Repositories", props! { repositories => rows }))
}

pub async fn destroy_repository(
    Authenticated(user): Authenticated<User>,
    Params((repository,)): Params<(u64,)>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user)?;
    let Some(row) = Repository::first_where(Repository::id.eq(repository)).await? else {
        laravel::abort!(404);
    };
    let summary = format!("Deleted repository #{} {}", row.id, row.name);
    let root = git::storage::root();
    let (owner_id, repository_id) = (row.owner_id, row.id);
    row.delete().await?;
    git::blocking(move || {
        crate::git::engine::remove(&root, owner_id, repository_id)?;
        crate::git::lfs::remove(&root, repository_id)
    })
    .await?;
    audit::record(&user, "repository.deleted", summary).await?;

    Ok(Redirect::back().with("status", "Repository deleted."))
}

pub async fn audit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;

    Ok(inertia::render(
        "Admin/Audit",
        props! { audit => recent_audit(LIST_LIMIT).await?, },
    ))
}

fn ensure_admin(user: &User) -> laravel::Result<()> {
    if !user.is_admin {
        laravel::abort!(403);
    }

    Ok(())
}

async fn find_user(id: u64) -> laravel::Result<User> {
    let Some(row) = User::first_where(User::id.eq(id)).await? else {
        laravel::abort!(404);
    };

    Ok(row)
}

async fn recent_audit(limit: u64) -> laravel::Result<Vec<AuditRow>> {
    Ok(AuditLog::query()
        .with(AuditLog::actor)
        .order_by(AuditLog::id.desc())
        .limit(limit)
        .get()
        .await?
        .iter()
        .map(|row| AuditRow {
            id: row.id,
            actor: row
                .actor
                .try_loaded()
                .and_then(|actor| actor.as_ref())
                .map(Profile::from),
            action: row.action.clone(),
            summary: row.summary.clone(),
            created_at: row.created_at,
        })
        .collect())
}
