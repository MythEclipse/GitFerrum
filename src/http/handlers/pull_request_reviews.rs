use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::handlers::access::Access;
use crate::models::{NotificationKind, PullRequest, PullRequestReview, PullRequestReviewer, ReviewState, User};
use crate::notifications;
use crate::webhooks;

#[laravel::input]
#[validate(authenticated)]
pub struct NewReview {
    pub state: ReviewState,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<NewReview>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let pull = find_pull_request(&view.repository.id, number).await?;
    if !pull.is_open() {
        invalid!(state => "Only open pull requests can be reviewed.");
    }
    if pull.author_id == view.signed_in().id {
        invalid!(state => "You can't review your own pull request.");
    }

    // One row per reviewer: a second verdict replaces the first.
    let existing = PullRequestReview::first_where(
        PullRequestReview::pull_request_id.eq(pull.id) & PullRequestReview::user_id.eq(view.signed_in().id),
    )
    .await?;
    match existing {
        Some(mut review) => {
            update!(review {
                state: form.state,
                body: form.body.clone(),
                dismissed_at: None,
                dismissed_by_id: None,
            })
            .await?;
        }
        None => {
            create!(PullRequestReview {
                pull_request: &pull,
                user: view.signed_in(),
                state: form.state,
                body: form.body.clone(),
                dismissed_at: None,
            })
            .await?;
        }
    }

    // Submitting the review fulfils a pending request to review this pull request.
    if let Some(request) = PullRequestReviewer::first_where(
        PullRequestReviewer::pull_request_id.eq(pull.id) & PullRequestReviewer::user_id.eq(view.signed_in().id),
    )
    .await?
    {
        request.delete().await?;
    }

    if let Some(author) = User::first_where(User::id.eq(pull.author_id)).await? {
        notifications::send(
            &view.repository,
            view.signed_in(),
            [author],
            NotificationKind::PullRequestReviewed,
            &pull.title,
            &notifications::path(&view.owner, &view.repository, "pulls", pull.number),
        )
        .await?;
    }

    webhooks::dispatch(
        &view.repository,
        view.signed_in(),
        "pull_request_reviewed",
        serde_json::json!({
            "pull_request": {
                "number": pull.number,
                "title": pull.title,
                "url": notifications::path(&view.owner, &view.repository, "pulls", pull.number),
            },
            "review": { "state": form.state },
        }),
    )
    .await?;

    Ok(redirect!(
        super::pull_requests::show,
        view.owner.username(),
        &view.repository.name,
        pull.number
    )
    .with(
        "status",
        match form.state {
            ReviewState::Approved => "Review submitted: approved.",
            ReviewState::ChangesRequested => "Review submitted: changes requested.",
        },
    ))
}

pub async fn dismiss(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, review)): Params<(String, String, i64, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let pull = find_pull_request(&view.repository.id, number).await?;
    let Some(mut row) = PullRequestReview::first_where(
        PullRequestReview::id.eq(review) & PullRequestReview::pull_request_id.eq(pull.id),
    )
    .await?
    else {
        laravel::abort!(404);
    };
    if !view.can_write() {
        laravel::abort!(403);
    }
    if !row.is_active() {
        invalid!(review => "This review is already dismissed.");
    }
    if row.user_id == view.signed_in().id {
        invalid!(review => "Submit a new verdict instead of dismissing your own review.");
    }

    let now: Timestamp = laravel::now().into();
    update!(row {
        dismissed_at: Some(now),
        dismissed_by_id: Some(view.signed_in().id),
    })
    .await?;

    Ok(Redirect::back().with("status", "Review dismissed."))
}

async fn find_pull_request(repository_id: &u64, number: i64) -> laravel::Result<PullRequest> {
    let Some(pull) =
        PullRequest::first_where(PullRequest::repository_id.eq(repository_id) & PullRequest::number.eq(number)).await?
    else {
        laravel::abort!(404);
    };

    Ok(pull)
}
