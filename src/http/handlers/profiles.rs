use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::activity;
use crate::models::{Follow, Owner, Repository, User, Visibility};

pub async fn show(auth: Auth<User>, Params(username): Params<String>) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let Some(user) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    if user.is_deleted() {
        laravel::abort!(404);
    }

    let repositories = Repository::query()
        .filter(
            Repository::owner_id.eq(user.id)
                & Repository::organization_id.is_null()
                & Repository::visibility.eq(Visibility::Public),
        )
        .order_by(Repository::updated_at.desc())
        .order_by(Repository::id.desc())
        .get()
        .await?;

    let profile = Profile::from(&user);
    let followers = Follow::follower_count(user.id).await?;
    let following = Follow::following_count(user.id).await?;
    let viewer_is_self = viewer.as_ref().is_some_and(|viewer| viewer.id == user.id);
    let is_following = match &viewer {
        Some(viewer) => {
            Follow::query()
                .filter(Follow::follower_id.eq(viewer.id) & Follow::followed_id.eq(user.id))
                .exists()
                .await?
        }
        None => false,
    };

    let activity = activity::user_feed(viewer.as_ref(), &user, 20).await?;

    Ok(inertia::render(
        "Users/Show",
        props! {
            profile,
            repositories,
            activity,
            followers,
            following,
            is_following,
            can_follow => viewer.is_some() && !viewer_is_self,
        },
    ))
}

/// The public shape of a user. Emails and other private settings never reach another user's page.
#[derive(serde::Serialize, Clone)]
pub struct Profile {
    pub username: String,
    pub name: String,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
    pub created_at: laravel::time::Timestamp,
}

impl From<&Owner> for Profile {
    fn from(owner: &Owner) -> Self {
        match owner {
            Owner::User(user) => Self::from(user),
            Owner::Organization(organization) => Self {
                username: organization.slug.clone(),
                name: organization.name.clone(),
                bio: organization.description.clone(),
                avatar_url: organization.avatar_url.clone(),
                created_at: organization.created_at,
            },
        }
    }
}

impl From<&User> for Profile {
    fn from(user: &User) -> Self {
        Self {
            username: user.username.clone(),
            name: user.name.clone(),
            bio: user.bio.clone(),
            avatar_url: user.avatar_url.clone(),
            created_at: user.created_at,
        }
    }
}
