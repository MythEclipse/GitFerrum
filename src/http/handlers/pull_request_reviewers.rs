use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::audit;
use crate::http::handlers::access::Access;
use crate::models::{NotificationKind, PullRequest, PullRequestReviewer, User};
use crate::notifications;

#[laravel::input]
#[validate(authenticated)]
pub struct NewReviewer {
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    pub username: String,
}

/// `POST /{owner}/{repo}/pulls/{number}/reviewers`: asks a user to review an open pull request.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<NewReviewer>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let pull = find_pull_request(&view.repository.id, number).await?;
    if !pull.is_open() {
        invalid!(username => "Only open pull requests can get reviewers.");
    }
    ensure_can_request(&view, &pull)?;
    let Some(target) = User::first_where(User::username.eq(&form.username)).await? else {
        invalid!(username => "There is no user with that username.");
    };
    if target.id == pull.author_id {
        invalid!(username => "The author of the pull request can't review it.");
    }
    if PullRequestReviewer::query()
        .filter(PullRequestReviewer::pull_request_id.eq(pull.id) & PullRequestReviewer::user_id.eq(target.id))
        .exists()
        .await?
    {
        invalid!(username => "That user is already a requested reviewer.");
    }

    create!(PullRequestReviewer {
        pull_request: &pull,
        user: &target,
        requested_by: view.signed_in(),
    })
    .await?;
    notifications::send(
        &view.repository,
        view.signed_in(),
        [target.clone()],
        NotificationKind::ReviewRequested,
        &pull.title,
        &notifications::path(&view.owner, &view.repository, "pulls", pull.number),
    )
    .await?;
    audit::record(
        view.signed_in(),
        "pull_request.reviewer_requested",
        format!(
            "Asked {} to review #{} in {}/{}",
            target.username,
            pull.number,
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(redirect!(
        super::pull_requests::show,
        view.owner.username(),
        &view.repository.name,
        pull.number
    )
    .with("status", "Review requested."))
}

/// `DELETE /{owner}/{repo}/pulls/{number}/reviewers/{username}`: drops a review request.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, reviewer)): Params<(String, String, i64, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let pull = find_pull_request(&view.repository.id, number).await?;
    ensure_can_request(&view, &pull)?;
    let Some(target) = User::first_where(User::username.eq(&reviewer)).await? else {
        laravel::abort!(404);
    };
    let Some(row) = PullRequestReviewer::first_where(
        PullRequestReviewer::pull_request_id.eq(pull.id) & PullRequestReviewer::user_id.eq(target.id),
    )
    .await?
    else {
        laravel::abort!(404);
    };
    row.delete().await?;

    Ok(redirect!(
        super::pull_requests::show,
        view.owner.username(),
        &view.repository.name,
        pull.number
    )
    .with("status", "Reviewer removed."))
}

/// The pull request author and anyone with write access may ask for (or drop) reviewers.
fn ensure_can_request(view: &Access, pull: &PullRequest) -> laravel::Result<()> {
    let allowed = view
        .user
        .as_ref()
        .is_some_and(|user| user.id == pull.author_id || view.can_write());
    if !allowed {
        laravel::abort!(403);
    }

    Ok(())
}

async fn find_pull_request(repository_id: &u64, number: i64) -> laravel::Result<PullRequest> {
    let Some(pull) =
        PullRequest::first_where(PullRequest::repository_id.eq(repository_id) & PullRequest::number.eq(number)).await?
    else {
        laravel::abort!(404);
    };

    Ok(pull)
}
