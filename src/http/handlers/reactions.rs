use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::access::Access;
use crate::models::{Issue, IssueComment, PullRequest, PullRequestComment, User};
use crate::reactions;

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleReaction {
    #[validate(required, max_length(30))]
    pub target: String,
    pub target_id: u64,
    #[validate(required, max_length(30))]
    pub reaction: String,
}

/// `POST /{owner}/{repo}/reactions`: toggles one emoji reaction of the signed-in user on an
/// issue, issue comment, pull request or pull request comment of this repository.
pub async fn toggle(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<ToggleReaction>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    if !reactions::valid_target(&form.target) {
        invalid!(reaction => "Unknown reaction target.");
    }
    if !reactions::valid_reaction(&form.reaction) {
        invalid!(reaction => "That reaction doesn't exist.");
    }
    ensure_in_repository(&view.repository.id, &form.target, form.target_id).await?;
    let added = reactions::toggle(view.signed_in(), &form.target, form.target_id, &form.reaction).await?;

    Ok(Redirect::back().with("status", if added { "Reaction added." } else { "Reaction removed." }))
}

/// The target must belong to the repository in the URL, or the request is a 404.
async fn ensure_in_repository(repository_id: &u64, target: &str, target_id: u64) -> laravel::Result<()> {
    let exists = match target {
        "issue" => {
            Issue::query()
                .filter(Issue::id.eq(target_id) & Issue::repository_id.eq(repository_id))
                .exists()
                .await?
        }
        "issue_comment" => match IssueComment::first_where(IssueComment::id.eq(target_id)).await? {
            Some(comment) => {
                Issue::query()
                    .filter(Issue::id.eq(comment.issue_id) & Issue::repository_id.eq(repository_id))
                    .exists()
                    .await?
            }
            None => false,
        },
        "pull_request" => {
            PullRequest::query()
                .filter(PullRequest::id.eq(target_id) & PullRequest::repository_id.eq(repository_id))
                .exists()
                .await?
        }
        "pull_request_comment" => match PullRequestComment::first_where(PullRequestComment::id.eq(target_id)).await? {
            Some(comment) => {
                PullRequest::query()
                    .filter(PullRequest::id.eq(comment.pull_request_id) & PullRequest::repository_id.eq(repository_id))
                    .exists()
                    .await?
            }
            None => false,
        },
        _ => false,
    };
    if !exists {
        laravel::abort!(404);
    }

    Ok(())
}
