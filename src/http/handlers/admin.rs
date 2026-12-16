use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::audit;
use crate::git;
use crate::http::handlers::profiles::Profile;
use crate::models::{
    AuditLog, Issue, Organization, OrganizationMember, PersonalAccessToken, PullRequest, Repository, User, Visibility,
    WorkflowJob, WorkflowRun, WorkflowStatus,
};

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

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSiteSettings {
    #[serde(default)]
    pub registration_enabled: bool,
    #[serde(default)]
    pub maintenance_mode: bool,
}

#[derive(Serialize)]
pub struct StorageUsageRow {
    pub area: String,
    pub bytes: u64,
    pub files: u64,
}

#[derive(Serialize)]
pub struct AdminJobRunRow {
    pub id: u64,
    pub repository: String,
    pub workflow_name: String,
    pub event: String,
    pub reference: String,
    pub status: WorkflowStatus,
    pub status_label: String,
    pub jobs_total: u64,
    pub jobs_done: u64,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct AdminTokenRow {
    pub id: u64,
    pub user: String,
    pub name: String,
    pub token_prefix: String,
    pub created_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct AdminOrganizationRow {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub members: u64,
    pub repositories: u64,
    pub created_at: Timestamp,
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

/// `GET /admin/settings`: site-wide switches (registration and maintenance mode).
pub async fn settings(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let snapshot = crate::settings::snapshot().await?;

    Ok(inertia::render(
        "Admin/Settings",
        props! {
            registration_enabled => snapshot.registration_enabled,
            maintenance_mode => snapshot.maintenance_mode,
        },
    ))
}

/// `PATCH /admin/settings`: saves the site-wide switches and audits the change.
pub async fn update_settings(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSiteSettings>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user)?;
    crate::settings::set(crate::settings::REGISTRATION_ENABLED, form.registration_enabled).await?;
    crate::settings::set(crate::settings::MAINTENANCE_MODE, form.maintenance_mode).await?;
    audit::record(
        &user,
        "settings.updated",
        format!(
            "Registration {}; maintenance mode {}",
            if form.registration_enabled { "open" } else { "closed" },
            if form.maintenance_mode { "on" } else { "off" }
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Settings saved."))
}

/// `GET /admin/organizations`: every organization with member and repository counts.
pub async fn organizations(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let mut rows = Vec::new();
    for organization in Organization::query()
        .order_by(Organization::name)
        .limit(LIST_LIMIT)
        .get()
        .await?
    {
        let members = OrganizationMember::query()
            .filter(OrganizationMember::organization_id.eq(organization.id))
            .count()
            .await?;
        let repositories = Repository::query()
            .filter(Repository::organization_id.eq(organization.id))
            .count()
            .await?;
        rows.push(AdminOrganizationRow {
            id: organization.id,
            slug: organization.slug,
            name: organization.name,
            members,
            repositories,
            created_at: organization.created_at,
        });
    }

    Ok(inertia::render("Admin/Organizations", props! { organizations => rows }))
}

/// `DELETE /admin/organizations/{organization}`: admins remove an organization that has no
/// repositories (deleting one is audited).
pub async fn destroy_organization(
    Authenticated(user): Authenticated<User>,
    Params((organization,)): Params<(u64,)>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user)?;
    let Some(organization) = Organization::first_where(Organization::id.eq(organization)).await? else {
        laravel::abort!(404);
    };
    if Repository::query()
        .filter(Repository::organization_id.eq(organization.id))
        .exists()
        .await?
    {
        invalid!(organization => "Delete the organization's repositories first.");
    }
    let summary = format!("{} ({}) as admin", organization.name, organization.slug);
    organization.delete().await?;
    audit::record(&user, "organization.deleted", summary).await?;

    Ok(Redirect::back().with("status", "Organization deleted."))
}

/// `GET /admin/tokens`: every personal access token with its owner, so admins can revoke one.
pub async fn tokens(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let mut rows = Vec::new();
    for token in PersonalAccessToken::query()
        .with(PersonalAccessToken::user)
        .order_by(PersonalAccessToken::id.desc())
        .limit(LIST_LIMIT)
        .get()
        .await?
    {
        let owner = token.user.try_loaded().expect("tokens load their user");
        rows.push(AdminTokenRow {
            id: token.id,
            user: owner.username.clone(),
            name: token.name.clone(),
            token_prefix: token.token_prefix.clone(),
            created_at: token.created_at,
            last_used_at: token.last_used_at,
            expires_at: token.expires_at,
        });
    }

    Ok(inertia::render("Admin/Tokens", props! { tokens => rows }))
}

/// `DELETE /admin/tokens/{token}`: admins revoke a personal access token; the revocation is
/// audited with the owner and prefix (never the token value).
pub async fn revoke_token(
    Authenticated(user): Authenticated<User>,
    Params((token,)): Params<(u64,)>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user)?;
    let Some(row) = PersonalAccessToken::query()
        .filter(PersonalAccessToken::id.eq(token))
        .with(PersonalAccessToken::user)
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    let owner = row.user.try_loaded().expect("tokens load their user");
    let summary = format!("Token {} ({}) of {}", row.name, row.token_prefix, owner.username);
    row.delete().await?;
    audit::record(&user, "token.revoked", summary).await?;

    Ok(Redirect::back().with("status", "Token revoked."))
}

/// `GET /admin/jobs`: background workflow runs across every repository with their job progress,
/// plus how many jobs are waiting or running right now.
pub async fn jobs(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let mut runs = Vec::new();
    for run in WorkflowRun::query()
        .with(WorkflowRun::repository)
        .order_by(WorkflowRun::id.desc())
        .limit(LIST_LIMIT)
        .get()
        .await?
    {
        let jobs = WorkflowJob::query()
            .filter(WorkflowJob::workflow_run_id.eq(run.id))
            .get()
            .await?;
        let total = jobs.len() as u64;
        let done = jobs.iter().filter(|job| job.status.is_finished()).count() as u64;
        let repository = run
            .repository
            .try_loaded()
            .map(|repository| repository.name.clone())
            .unwrap_or_default();
        runs.push(AdminJobRunRow {
            id: run.id,
            repository,
            workflow_name: run.workflow_name,
            event: run.event,
            reference: run.reference,
            status_label: run.status.label().to_owned(),
            status: run.status,
            jobs_total: total,
            jobs_done: done,
            created_at: run.created_at,
        });
    }
    let queued_jobs = WorkflowJob::query()
        .filter(WorkflowJob::status.eq(WorkflowStatus::Queued))
        .count()
        .await?;
    let running_jobs = WorkflowJob::query()
        .filter(WorkflowJob::status.eq(WorkflowStatus::InProgress))
        .count()
        .await?;

    Ok(inertia::render(
        "Admin/Jobs",
        props! {
            runs,
            queued_jobs,
            running_jobs,
        },
    ))
}

/// Walks a directory summing file sizes; unreadable entries count as zero.
fn directory_usage(path: &std::path::Path) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            let (child_bytes, child_files) = directory_usage(&entry.path());
            bytes += child_bytes;
            files += child_files;
        } else if kind.is_file() {
            bytes += entry.metadata().map(|metadata| metadata.len()).unwrap_or(0);
            files += 1;
        }
    }

    (bytes, files)
}

/// `GET /admin/health`: storage root and disk usage per area, repository count and how long the
/// process has been up.
pub async fn health(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user)?;
    let root = git::storage::root();
    let areas = [
        ("repositories", root.join("users")),
        ("lfs", root.join("lfs")),
        ("packages", root.join("packages")),
        ("crates", root.join("registry")),
        ("npm", root.join("npm")),
        ("workflow artifacts", root.join("workflow-artifacts")),
    ];
    let computed = root.clone();
    let usage: Vec<StorageUsageRow> = crate::git::blocking(move || {
        Ok(areas
            .iter()
            .map(|(area, path)| {
                let (bytes, files) = directory_usage(path);
                StorageUsageRow {
                    area: (*area).to_owned(),
                    bytes,
                    files,
                }
            })
            .collect::<Vec<_>>())
    })
    .await?;
    let repositories = Repository::query().count().await?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    let uptime_seconds = now.saturating_sub(crate::metrics::get().process_started_unix());

    Ok(inertia::render(
        "Admin/Health",
        props! {
            storage_root => computed.to_string_lossy().to_string(),
            repositories,
            uptime_seconds,
            usage,
        },
    ))
}
