use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{Repository, User, Visibility};

async fn repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await
}

#[laravel::test]
async fn reactions_toggle_on_issues_and_comments_and_are_counted(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let _repository = repository(&alice, "forge").await?;
    let _other = repository(&alice, "other").await?;
    let base = format!("/{}/forge", alice.username);

    app.post(format!("{base}/issues"))
        .acting_as(&alice)
        .form([("title", "React to me"), ("body", "body")])
        .await
        .assert_redirect();
    app.post(format!("{base}/issues/1/comments"))
        .acting_as(&bob)
        .form([("body", "a comment")])
        .await
        .assert_redirect();
    app.post(format!("/{}/other/issues", alice.username))
        .acting_as(&alice)
        .form([("title", "Elsewhere"), ("body", "")])
        .await
        .assert_redirect();

    let page = app
        .get(format!("{base}/issues/1"))
        .acting_as(&bob)
        .await
        .assert_inertia();
    let issue_id = page
        .prop("issue.id")
        .and_then(|value| value.as_u64())
        .expect("the issue id");
    let comment_id = page
        .prop("comments.0.id")
        .and_then(|value| value.as_u64())
        .expect("the comment id");

    // Guests can't react.
    app.post(format!("{base}/reactions"))
        .json(json!({ "target": "issue", "target_id": issue_id, "reaction": "+1" }))
        .await
        .assert_unauthorized();

    app.post(format!("{base}/reactions"))
        .acting_as(&bob)
        .json(json!({ "target": "issue", "target_id": issue_id, "reaction": "+1" }))
        .await
        .assert_redirect();

    let bob_page = app
        .get(format!("{base}/issues/1"))
        .acting_as(&bob)
        .await
        .assert_inertia();
    bob_page
        .has_count("issue.reactions", 1)
        .equals("issue.reactions.0.reaction", "+1")
        .equals("issue.reactions.0.count", 1)
        .equals("issue.reactions.0.reacted", true);
    app.get(format!("{base}/issues/1"))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .equals("issue.reactions.0.reacted", false);

    // A second reaction keeps the fixed display order (+1 before laugh).
    app.post(format!("{base}/reactions"))
        .acting_as(&bob)
        .json(json!({ "target": "issue", "target_id": issue_id, "reaction": "laugh" }))
        .await
        .assert_redirect();
    let page = app
        .get(format!("{base}/issues/1"))
        .acting_as(&bob)
        .await
        .assert_inertia();
    page.has_count("issue.reactions", 2)
        .equals("issue.reactions.0.reaction", "+1")
        .equals("issue.reactions.1.reaction", "laugh");

    // Toggling the same reaction again removes it.
    app.post(format!("{base}/reactions"))
        .acting_as(&bob)
        .json(json!({ "target": "issue", "target_id": issue_id, "reaction": "+1" }))
        .await
        .assert_redirect();
    app.get(format!("{base}/issues/1"))
        .acting_as(&bob)
        .await
        .assert_inertia()
        .has_count("issue.reactions", 1)
        .equals("issue.reactions.0.reaction", "laugh");

    // Comments take reactions too.
    app.post(format!("{base}/reactions"))
        .acting_as(&alice)
        .json(json!({ "target": "issue_comment", "target_id": comment_id, "reaction": "heart" }))
        .await
        .assert_redirect();
    app.get(format!("{base}/issues/1"))
        .acting_as(&bob)
        .await
        .assert_inertia()
        .has_count("comments.0.reactions", 1)
        .equals("comments.0.reactions.0.reaction", "heart")
        .equals("comments.0.reactions.0.reacted", false);

    // Unknown reactions and targets are validation errors; foreign targets are 404.
    app.post(format!("{base}/reactions"))
        .acting_as(&bob)
        .json(json!({ "target": "issue", "target_id": issue_id, "reaction": "bogus" }))
        .await
        .assert_status(422);
    app.post(format!("{base}/reactions"))
        .acting_as(&bob)
        .json(json!({ "target": "bogus", "target_id": issue_id, "reaction": "+1" }))
        .await
        .assert_status(422);
    app.post(format!("{base}/reactions"))
        .acting_as(&bob)
        .json(json!({ "target": "issue", "target_id": issue_id + 100_000, "reaction": "+1" }))
        .await
        .assert_not_found();

    Ok(())
}
