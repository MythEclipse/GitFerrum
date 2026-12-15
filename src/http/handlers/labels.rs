use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::{Label, User};

#[laravel::input]
#[validate(authenticated)]
pub struct LabelInput {
    #[validate(required, max_length(50))]
    pub name: String,
    #[validate(required, max_length(7))]
    pub color: String,
    #[validate(max_length(200))]
    pub description: Option<String>,
}

pub async fn index(
    auth: Auth<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let labels = labels_for(&view.repository.id).await?;

    Ok(inertia::render(
        "Repositories/Labels",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            labels,
            can_write => view.can_write(),
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<LabelInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let name = label_name(&form.name)?;
    let color = label_color(&form.color)?;
    ensure_unique(&view.repository.id, &name, None).await?;

    create!(Label {
        repository: &view.repository,
        name: &name,
        color: color,
        description: form.description.clone(),
    })
    .await?;

    Ok(Redirect::back().with("status", "Label created."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, label)): Params<(String, String, u64)>,
    Valid(form): Valid<LabelInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let mut row = find_label(&view.repository.id, label).await?;
    let name = label_name(&form.name)?;
    let color = label_color(&form.color)?;
    ensure_unique(&view.repository.id, &name, Some(row.id)).await?;

    update!(row {
        name: name.clone(),
        color: color,
        description: form.description.clone(),
    })
    .await?;

    Ok(Redirect::back().with("status", "Label updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, label)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let row = find_label(&view.repository.id, label).await?;
    row.delete().await?;

    Ok(Redirect::back().with("status", "Label deleted."))
}

async fn labels_for(repository_id: &u64) -> laravel::Result<Vec<Label>> {
    Label::query()
        .filter(Label::repository_id.eq(repository_id))
        .order_by(Label::name)
        .get()
        .await
}

fn ensure_can_write(view: &Access) -> laravel::Result<()> {
    if !view.can_write() {
        laravel::abort!(403);
    }

    Ok(())
}

fn label_name(input: &str) -> laravel::Result<String> {
    let name = input.trim().to_owned();
    if name.is_empty() {
        invalid!(name => "The label needs a name.");
    }

    Ok(name)
}

fn label_color(input: &str) -> laravel::Result<String> {
    let Some(color) = Label::normalize_color(input) else {
        invalid!(color => "Colours are six hex digits, like d73a4a.");
    };

    Ok(color)
}

async fn ensure_unique(
    repository_id: &u64,
    name: &str,
    except: Option<u64>,
) -> laravel::Result<()> {
    let mut condition = Label::repository_id.eq(repository_id) & Label::name.eq(name);
    if let Some(except) = except {
        condition = condition & Label::id.ne(except);
    }
    if Label::query().filter(condition).exists().await? {
        invalid!(name => "This repository already has a label with that name.");
    }

    Ok(())
}

async fn find_label(repository_id: &u64, id: u64) -> laravel::Result<Label> {
    let Some(label) = Label::first_where(Label::id.eq(id) & Label::repository_id.eq(repository_id))
        .await?
    else {
        laravel::abort!(404);
    };

    Ok(label)
}
