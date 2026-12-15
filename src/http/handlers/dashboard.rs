use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Repository, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let repositories = Repository::query()
        .filter(Repository::owner_id.eq(user.id))
        .order_by(Repository::updated_at.desc())
        .order_by(Repository::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Dashboard", props! { repositories }))
}
