use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::access::Access;
use crate::models::{NotificationKind, PullRequest, PullRequestComment, User};
use crate::notifications;
use crate::webhooks;

#[laravel::input]
#[validate(authenticated)]
pub struct NewComment {
    #[validate(required, max_length(65_535))]
    pub body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<NewComment>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let pull = find_pull_request(&view.repository.id, number).await?;

    create!(pull.comments() {
        body: &form.body,
        user: view.signed_in(),
    })
    .await?;

    let mut recipients = notifications::owners(&view.owner).await?;
    if let Some(author) = User::first_where(User::id.eq(pull.author_id)).await? {
        recipients.push(author);
    }
    let commenters: Vec<User> = PullRequestComment::query()
        .filter(PullRequestComment::pull_request_id.eq(pull.id))
        .with(PullRequestComment::user)
        .get()
        .await?
        .into_iter()
        .filter_map(|comment| comment.user.try_loaded().cloned())
        .collect();
    recipients.extend(commenters);
    notifications::send(
        &view.repository,
        view.signed_in(),
        recipients,
        NotificationKind::PullRequestCommented,
        &pull.title,
        &notifications::path(&view.owner, &view.repository, "pulls", pull.number),
    )
    .await?;
    notifications::send_mentions(
        &view.repository,
        view.signed_in(),
        &form.body,
        &pull.title,
        &notifications::path(&view.owner, &view.repository, "pulls", pull.number),
    )
    .await?;
    webhooks::dispatch(
        &view.repository,
        view.signed_in(),
        "pull_request_commented",
        serde_json::json!({
            "pull_request": {
                "number": pull.number,
                "title": pull.title,
                "url": notifications::path(&view.owner, &view.repository, "pulls", pull.number),
            },
            "comment": { "body": form.body },
        }),
    )
    .await?;

    Ok(redirect!(
        super::pull_requests::show,
        view.owner.username(),
        &view.repository.name,
        pull.number
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, comment)): Params<(String, String, i64, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let pull = find_pull_request(&view.repository.id, number).await?;
    let Some(row) = PullRequestComment::first_where(
        PullRequestComment::id.eq(comment) & PullRequestComment::pull_request_id.eq(pull.id),
    )
    .await?
    else {
        laravel::abort!(404);
    };
    if !row.can_delete(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }
    row.delete().await?;

    Ok(redirect!(
        super::pull_requests::show,
        view.owner.username(),
        &view.repository.name,
        pull.number
    ))
}

async fn find_pull_request(repository_id: &u64, number: i64) -> laravel::Result<PullRequest> {
    let Some(pull) =
        PullRequest::first_where(PullRequest::repository_id.eq(repository_id) & PullRequest::number.eq(number)).await?
    else {
        laravel::abort!(404);
    };

    Ok(pull)
}
