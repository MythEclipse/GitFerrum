use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::{Milestone, User};

#[laravel::input]
#[validate(authenticated)]
pub struct MilestoneInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    pub due_on: Option<String>,
    #[serde(default)]
    pub closed: bool,
}

#[derive(Serialize)]
pub struct MilestoneRow {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub due_on: Option<Date>,
    pub closed: bool,
    pub issue_count: u64,
}

pub async fn index(
    auth: Auth<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let milestones = Milestone::query()
        .filter(Milestone::repository_id.eq(view.repository.id))
        .with_count(Milestone::issues)
        .order_by(Milestone::title)
        .get()
        .await?;
    let rows: Vec<MilestoneRow> = milestones
        .into_iter()
        .map(|milestone| {
            let issue_count = milestone.issues.count();
            let closed = milestone.is_closed();
            MilestoneRow {
                id: milestone.id,
                title: milestone.title,
                description: milestone.description,
                due_on: milestone.due_on,
                closed,
                issue_count,
            }
        })
        .collect();

    Ok(inertia::render(
        "Repositories/Milestones",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            milestones => rows,
            can_write => view.can_write(),
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<MilestoneInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let due_on = parse_due_on(form.due_on.as_deref())?;

    create!(Milestone {
        repository: &view.repository,
        title: &form.title,
        description: form.description.clone(),
        due_on: due_on,
        closed_at: None,
    })
    .await?;

    Ok(Redirect::back().with("status", "Milestone created."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, milestone)): Params<(String, String, u64)>,
    Valid(form): Valid<MilestoneInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let mut row = find_milestone(&view.repository.id, milestone).await?;
    let due_on = parse_due_on(form.due_on.as_deref())?;
    let closed_at: Option<Timestamp> = match (row.is_closed(), form.closed) {
        (true, false) => None,
        (false, true) => Some(laravel::now().into()),
        (_, _) => row.closed_at,
    };

    update!(row {
        title: form.title.clone(),
        description: form.description.clone(),
        due_on: due_on,
        closed_at: closed_at,
    })
    .await?;

    Ok(Redirect::back().with("status", "Milestone updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, milestone)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let row = find_milestone(&view.repository.id, milestone).await?;
    row.delete().await?;

    Ok(Redirect::back().with("status", "Milestone deleted."))
}

fn ensure_can_write(view: &Access) -> laravel::Result<()> {
    if !view.can_write() {
        laravel::abort!(403);
    }

    Ok(())
}

fn parse_due_on(value: Option<&str>) -> laravel::Result<Option<Date>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    match value.parse::<Date>() {
        Ok(date) => Ok(Some(date)),
        Err(_) => invalid!(due_on => "Due dates look like 2026-12-31."),
    }
}

async fn find_milestone(repository_id: &u64, id: u64) -> laravel::Result<Milestone> {
    let Some(milestone) =
        Milestone::first_where(Milestone::id.eq(id) & Milestone::repository_id.eq(repository_id))
            .await?
    else {
        laravel::abort!(404);
    };

    Ok(milestone)
}
