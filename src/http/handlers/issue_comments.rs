use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::access::Access;
use crate::models::{Issue, IssueComment, NotificationKind, User};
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
    let issue = find_issue(&view.repository.id, number).await?;

    create!(issue.comments() {
        body: &form.body,
        user: view.signed_in(),
    })
    .await?;

    let mut recipients = notifications::owners(&view.owner).await?;
    if let Some(author) = User::first_where(User::id.eq(issue.author_id)).await? {
        recipients.push(author);
    }
    let commenters: Vec<User> = IssueComment::query()
        .filter(IssueComment::issue_id.eq(issue.id))
        .with(IssueComment::user)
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
        NotificationKind::IssueCommented,
        &issue.title,
        &notifications::path(&view.owner, &view.repository, "issues", issue.number),
    )
    .await?;
    notifications::send_mentions(
        &view.repository,
        view.signed_in(),
        &form.body,
        &issue.title,
        &notifications::path(&view.owner, &view.repository, "issues", issue.number),
    )
    .await?;
    webhooks::dispatch(
        &view.repository,
        view.signed_in(),
        "issue_commented",
        serde_json::json!({
            "issue": {
                "number": issue.number,
                "title": issue.title,
                "url": notifications::path(&view.owner, &view.repository, "issues", issue.number),
            },
            "comment": { "body": form.body },
        }),
    )
    .await?;

    Ok(redirect!(
        super::issues::show,
        view.owner.username(),
        &view.repository.name,
        issue.number
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, comment)): Params<(String, String, i64, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let issue = find_issue(&view.repository.id, number).await?;
    let Some(row) =
        IssueComment::first_where(IssueComment::id.eq(comment) & IssueComment::issue_id.eq(issue.id)).await?
    else {
        laravel::abort!(404);
    };
    if !row.can_delete(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }
    row.delete().await?;

    Ok(redirect!(
        super::issues::show,
        view.owner.username(),
        &view.repository.name,
        issue.number
    ))
}

async fn find_issue(repository_id: &u64, number: i64) -> laravel::Result<Issue> {
    let Some(issue) = Issue::first_where(Issue::repository_id.eq(repository_id) & Issue::number.eq(number)).await?
    else {
        laravel::abort!(404);
    };

    Ok(issue)
}
