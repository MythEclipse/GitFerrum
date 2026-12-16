use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::audit;
use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::{BranchProtection, User};
use crate::statuses;

#[laravel::input]
#[validate(authenticated)]
pub struct ProtectionInput {
    #[validate(required, max_length(100))]
    pub pattern: String,
    #[serde(default)]
    #[validate(max_value(10))]
    pub required_approvals: u32,
    #[serde(default)]
    pub restrict_pushes: bool,
    #[serde(default)]
    pub allow_deletions: bool,
    /// Comma separated required status check contexts.
    #[serde(default)]
    #[validate(max_length(2000))]
    pub required_checks: Option<String>,
}

#[derive(serde::Serialize)]
pub struct ProtectionView {
    pub id: u64,
    pub pattern: String,
    pub required_approvals: u32,
    pub restrict_pushes: bool,
    pub allow_deletions: bool,
    pub required_checks: Vec<String>,
}

pub async fn index(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_admin(&view)?;
    let mut protections: Vec<ProtectionView> = Vec::new();
    for row in protections_for(&view.repository.id).await? {
        protections.push(ProtectionView {
            id: row.id,
            pattern: row.pattern.clone(),
            required_approvals: row.required_approvals,
            restrict_pushes: row.restrict_pushes,
            allow_deletions: row.allow_deletions,
            required_checks: statuses::checks_for_protection(&row.id).await?,
        });
    }

    Ok(inertia::render(
        "Repositories/ProtectedBranches",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            protections,
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<ProtectionInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_admin(&view)?;
    let pattern = checked_pattern(&form.pattern)?;
    ensure_unique(&view.repository.id, &pattern, None).await?;
    let checks = statuses::parse_required_checks(form.required_checks.as_deref())?;

    let protection = create!(BranchProtection {
        repository: &view.repository,
        pattern: &pattern,
        required_approvals: form.required_approvals,
        restrict_pushes: form.restrict_pushes,
        allow_deletions: form.allow_deletions,
    })
    .await?;
    statuses::replace_required_checks(&protection.id, &checks).await?;

    audit::record(
        view.signed_in(),
        "branch_protection.created",
        format!(
            "Protected `{pattern}` in {}/{}",
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Branch protection added."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, protection)): Params<(String, String, u64)>,
    Valid(form): Valid<ProtectionInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_admin(&view)?;
    let mut row = find_protection(&view.repository.id, protection).await?;
    let pattern = checked_pattern(&form.pattern)?;
    ensure_unique(&view.repository.id, &pattern, Some(row.id)).await?;
    let checks = statuses::parse_required_checks(form.required_checks.as_deref())?;

    update!(row {
        pattern: pattern.clone(),
        required_approvals: form.required_approvals,
        restrict_pushes: form.restrict_pushes,
        allow_deletions: form.allow_deletions,
    })
    .await?;
    statuses::replace_required_checks(&row.id, &checks).await?;

    audit::record(
        view.signed_in(),
        "branch_protection.updated",
        format!(
            "Updated `{pattern}` in {}/{}",
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Branch protection updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, protection)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_admin(&view)?;
    let row = find_protection(&view.repository.id, protection).await?;
    let pattern = row.pattern.clone();
    row.delete().await?;
    audit::record(
        view.signed_in(),
        "branch_protection.deleted",
        format!(
            "Removed protection for `{pattern}` in {}/{}",
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(Redirect::back().with("status", "Branch protection removed."))
}

fn ensure_admin(view: &Access) -> laravel::Result<()> {
    if !view.can_administer() {
        laravel::abort!(403);
    }

    Ok(())
}

fn checked_pattern(input: &str) -> laravel::Result<String> {
    let pattern = input.trim().to_owned();
    if !BranchProtection::valid_pattern(&pattern) {
        invalid!(pattern => "Use a branch name or glob such as `main` or `release/*`.");
    }

    Ok(pattern)
}

async fn ensure_unique(repository_id: &u64, pattern: &str, except: Option<u64>) -> laravel::Result<()> {
    let base = BranchProtection::repository_id.eq(repository_id) & BranchProtection::pattern.eq(pattern);
    let condition = match except {
        Some(except) => base & BranchProtection::id.ne(except),
        None => base,
    };
    if BranchProtection::query().filter(condition).exists().await? {
        invalid!(pattern => "This repository already protects that pattern.");
    }

    Ok(())
}

async fn protections_for(repository_id: &u64) -> laravel::Result<Vec<BranchProtection>> {
    BranchProtection::query()
        .filter(BranchProtection::repository_id.eq(repository_id))
        .order_by(BranchProtection::pattern)
        .get()
        .await
}

async fn find_protection(repository_id: &u64, id: u64) -> laravel::Result<BranchProtection> {
    let Some(row) =
        BranchProtection::first_where(BranchProtection::id.eq(id) & BranchProtection::repository_id.eq(repository_id))
            .await?
    else {
        laravel::abort!(404);
    };

    Ok(row)
}
