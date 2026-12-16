use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::access::Access;
use crate::models::{NotificationKind, PullRequest, PullRequestInlineComment, User};
use crate::notifications;

#[laravel::input]
#[validate(authenticated)]
pub struct NewInlineComment {
    #[validate(required, max_length(1024))]
    pub path: String,
    pub line: i64,
    #[validate(required, max_length(65_535))]
    pub body: String,
}

/// `POST /{owner}/{repo}/pulls/{number}/inline-comments`: adds a review comment anchored to a
/// changed line of the pull request's diff.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<NewInlineComment>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let pull = find_pull_request(&view.repository.id, number).await?;
    if !pull.is_open() {
        invalid!(body => "Only open pull requests can get inline comments.");
    }
    if form.line < 1 {
        invalid!(line => "Pick a line in the diff.");
    }
    let summary = super::pull_requests::git_summary(&view, &pull.source_branch, &pull.target_branch).await?;
    let anchored = summary.changes.iter().any(|change| {
        change.path == form.path
            && change.hunks.iter().any(|hunk| {
                hunk.lines
                    .iter()
                    .any(|line| line.new_line == u32::try_from(form.line).ok())
            })
    });
    if !anchored {
        invalid!(line => "That line is not part of the pull request's diff.");
    }

    let comment = create!(PullRequestInlineComment {
        pull_request: &pull,
        user: view.signed_in(),
        path: form.path.as_str(),
        line: form.line,
        body: form.body.as_str(),
    })
    .await?;
    let url = notifications::path(&view.owner, &view.repository, "pulls", pull.number);
    if let Some(author) = User::first_where(User::id.eq(pull.author_id)).await? {
        notifications::send(
            &view.repository,
            view.signed_in(),
            [author],
            NotificationKind::PullRequestCommented,
            &pull.title,
            &url,
        )
        .await?;
    }
    notifications::send_mentions(&view.repository, view.signed_in(), &form.body, &pull.title, &url).await?;

    Ok(Redirect::back().with("status", format!("Comment added on {}:{}.", comment.path, comment.line)))
}

/// `DELETE /{owner}/{repo}/pulls/{number}/inline-comments/{comment}`
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, comment)): Params<(String, String, i64, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let pull = find_pull_request(&view.repository.id, number).await?;
    let Some(row) = PullRequestInlineComment::first_where(
        PullRequestInlineComment::id.eq(comment) & PullRequestInlineComment::pull_request_id.eq(pull.id),
    )
    .await?
    else {
        laravel::abort!(404);
    };
    if !row.can_delete(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }
    row.delete().await?;

    Ok(Redirect::back().with("status", "Inline comment deleted."))
}

async fn find_pull_request(repository_id: &u64, number: i64) -> laravel::Result<PullRequest> {
    let Some(pull) =
        PullRequest::first_where(PullRequest::repository_id.eq(repository_id) & PullRequest::number.eq(number)).await?
    else {
        laravel::abort!(404);
    };

    Ok(pull)
}

/// `POST /{owner}/{repo}/pulls/{number}/inline-comments/{comment}/resolve`: marks an inline
/// review thread resolved (write access or the pull request author).
pub async fn resolve(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, comment)): Params<(String, String, i64, u64)>,
) -> laravel::Result<Redirect> {
    set_resolved(&user, &username, &name, number, comment, true).await
}

/// `DELETE /{owner}/{repo}/pulls/{number}/inline-comments/{comment}/resolve`: reopens a resolved
/// inline review thread.
pub async fn reopen(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, comment)): Params<(String, String, i64, u64)>,
) -> laravel::Result<Redirect> {
    set_resolved(&user, &username, &name, number, comment, false).await
}

async fn set_resolved(
    user: &User,
    username: &str,
    name: &str,
    number: i64,
    comment: u64,
    resolved: bool,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user.clone()), username, name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let pull = find_pull_request(&view.repository.id, number).await?;
    let Some(mut row) = PullRequestInlineComment::first_where(
        PullRequestInlineComment::id.eq(comment) & PullRequestInlineComment::pull_request_id.eq(pull.id),
    )
    .await?
    else {
        laravel::abort!(404);
    };
    if !row.can_resolve(user, view.can_write(), pull.author_id) {
        laravel::abort!(403);
    }
    if resolved {
        let now: laravel::time::Timestamp = laravel::now().into();
        update!(row {
            resolved_at: Some(now),
            resolved_by_id: Some(view.signed_in().id),
        })
        .await?;
    } else {
        update!(row {
            resolved_at: None,
            resolved_by_id: None,
        })
        .await?;
    }

    Ok(Redirect::back().with(
        "status",
        if resolved {
            "Thread resolved."
        } else {
            "Thread reopened."
        },
    ))
}
