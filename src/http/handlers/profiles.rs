use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Repository, User, Visibility};

pub async fn show(Params(username): Params<String>) -> laravel::Result<Page> {
    let Some(user) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };

    let repositories = Repository::query()
        .filter(Repository::owner_id.eq(user.id) & Repository::visibility.eq(Visibility::Public))
        .order_by(Repository::updated_at.desc())
        .order_by(Repository::id.desc())
        .get()
        .await?;

    let profile = Profile::from(&user);

    Ok(inertia::render("Users/Show", props! { profile, repositories }))
}

/// The public shape of a user. Emails and other private settings never reach another user's page.
#[derive(serde::Serialize)]
pub struct Profile {
    pub username: String,
    pub name: String,
    pub bio: Option<String>,
    pub created_at: laravel::time::Timestamp,
}

impl From<&User> for Profile {
    fn from(user: &User) -> Self {
        Self {
            username: user.username.clone(),
            name: user.name.clone(),
            bio: user.bio.clone(),
            created_at: user.created_at,
        }
    }
}
