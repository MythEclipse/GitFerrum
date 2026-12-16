use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::access::Access;
use crate::models::{Follow, RepositoryStar, RepositoryWatch, User};

/// `POST /{owner}/{repo}/star`: star a repository you can see.
pub async fn star(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let user = view.signed_in();
    let exists = RepositoryStar::query()
        .filter(RepositoryStar::user_id.eq(user.id) & RepositoryStar::repository_id.eq(view.repository.id))
        .exists()
        .await?;
    if !exists {
        create!(RepositoryStar {
            user: user,
            repository: &view.repository,
        })
        .await?;
    }

    Ok(Redirect::back())
}

/// `DELETE /{owner}/{repo}/star`: remove your star.
pub async fn unstar(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let rows = RepositoryStar::query()
        .filter(RepositoryStar::user_id.eq(view.signed_in().id) & RepositoryStar::repository_id.eq(view.repository.id))
        .get()
        .await?;
    for row in rows {
        row.delete().await?;
    }

    Ok(Redirect::back())
}

/// `POST /{owner}/{repo}/watch`: get notified about this repository's issues and pull requests.
pub async fn watch(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let user = view.signed_in();
    let exists = RepositoryWatch::query()
        .filter(RepositoryWatch::user_id.eq(user.id) & RepositoryWatch::repository_id.eq(view.repository.id))
        .exists()
        .await?;
    if !exists {
        create!(RepositoryWatch {
            user: user,
            repository: &view.repository,
        })
        .await?;
    }

    Ok(Redirect::back())
}

/// `DELETE /{owner}/{repo}/watch`: stop watching.
pub async fn unwatch(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let rows = RepositoryWatch::query()
        .filter(
            RepositoryWatch::user_id.eq(view.signed_in().id) & RepositoryWatch::repository_id.eq(view.repository.id),
        )
        .get()
        .await?;
    for row in rows {
        row.delete().await?;
    }

    Ok(Redirect::back())
}

/// `POST /users/{username}/follow`: follow another user.
pub async fn follow(
    Authenticated(user): Authenticated<User>,
    Params(username): Params<String>,
) -> laravel::Result<Redirect> {
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    if target.id == user.id {
        invalid!(follow => "You can't follow yourself.");
    }
    Follow::follow(user.id, target.id).await?;
    Ok(Redirect::back())
}

/// `DELETE /users/{username}/follow`: unfollow.
pub async fn unfollow(
    Authenticated(user): Authenticated<User>,
    Params(username): Params<String>,
) -> laravel::Result<Redirect> {
    let Some(target) = User::first_where(User::username.eq(&username)).await? else {
        laravel::abort!(404);
    };
    Follow::unfollow(user.id, target.id).await?;

    Ok(Redirect::back())
}
