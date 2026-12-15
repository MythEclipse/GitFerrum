use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::access::Access;
use crate::models::{Issue, IssueComment, User};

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

    Ok(redirect!(
        super::issues::show,
        &view.owner.username,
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
    let Some(row) = IssueComment::first_where(
        IssueComment::id.eq(comment) & IssueComment::issue_id.eq(issue.id),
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
        super::issues::show,
        &view.owner.username,
        &view.repository.name,
        issue.number
    ))
}

async fn find_issue(repository_id: &u64, number: i64) -> laravel::Result<Issue> {
    let Some(issue) = Issue::first_where(
            Issue::repository_id.eq(repository_id) & Issue::number.eq(number),
        )
        .await?
    else {
        laravel::abort!(404);
    };

    Ok(issue)
}
