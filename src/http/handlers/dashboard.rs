use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::activity;
use crate::models::{Repository, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let repositories = Repository::query()
        .filter(Repository::owner_id.eq(user.id) & Repository::organization_id.is_null())
        .order_by(Repository::updated_at.desc())
        .order_by(Repository::id.desc())
        .get()
        .await?;

    let activity = activity::dashboard_feed(&user, 20).await?;

    Ok(inertia::render("Dashboard", props! { repositories, activity }))
}
