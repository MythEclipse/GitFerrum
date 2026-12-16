use gix::hash::ObjectId;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{
    Notification, NotificationKind, PullRequest, PullRequestInlineComment, PullRequestState, Repository, User,
    Visibility,
};

fn signature() -> gix::actor::Signature {
    gix::actor::Signature {
        name: "Ada Lovelace".into(),
        email: "ada@example.com".into(),
        time: gix::date::Time {
            seconds: 1_700_000_000,
            offset: 0,
        },
    }
}

fn commit(
    repository: &Repository,
    reference: &str,
    parent: Option<ObjectId>,
    files: &[(&str, &str)],
    message: &str,
) -> laravel::Result<ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let mut entries = Vec::new();
    for (name, content) in files {
        let blob = repo.write_blob(content.as_bytes())?.detach();
        entries.push(gix::objs::tree::Entry {
            mode: gix::objs::tree::EntryKind::Blob.into(),
            filename: gix::bstr::BString::from(*name),
            oid: blob,
        });
    }
    let tree = repo.write_object(&gix::objs::Tree { entries })?.detach();
    let object = gix::objs::Commit {
        tree,
        parents: parent.into_iter().collect(),
        author: signature(),
        committer: signature(),
        encoding: None,
        message: format!("{message}\n").into(),
        extra_headers: Vec::new(),
    };
    let id = repo.write_object(&object)?.detach();
    let name = gix::refs::FullName::try_from(reference.to_owned()).unwrap();
    let previous = match repo.try_find_reference(reference)? {
        Some(existing) => gix::refs::transaction::PreviousValue::MustExistAndMatch(existing.id().detach().into()),
        None => gix::refs::transaction::PreviousValue::MustNotExist,
    };
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        name,
        id,
        previous,
        "test commit",
    ))?;

    Ok(id)
}

struct Fixture {
    owner: User,
    contributor: User,
    other: User,
    repository: Repository,
    pull: PullRequest,
}

async fn fixture(app: &Application) -> laravel::Result<Fixture> {
    let owner = User::factory().create().await?;
    let contributor = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = create!(Repository::factory() {
        owner: &owner,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let base = commit(
        &repository,
        "refs/heads/main",
        None,
        &[("README.md", "line one\nline two\n")],
        "Initial commit",
    )?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "line one\nline two changed\nline three\n")],
        "Change the lines",
    )?;
    app.post(format!("/{}/forge/pulls", owner.username))
        .acting_as(&contributor)
        .form([
            ("title", "Add a feature"),
            ("body", "Changes README"),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect();
    let pull = PullRequest::query()
        .filter(PullRequest::repository_id.eq(repository.id))
        .order_by(PullRequest::id.desc())
        .first()
        .await?
        .expect("the pull request exists");

    Ok(Fixture {
        owner,
        contributor,
        other,
        repository,
        pull,
    })
}

#[laravel::test]
async fn inline_comments_anchor_to_diff_lines_and_ping_mentions(app: Application) -> laravel::Result<()> {
    let Fixture {
        owner,
        contributor,
        other,
        repository,
        pull,
    } = fixture(&app).await?;
    let base = format!("/{}/forge", owner.username);
    let url = format!("{base}/pulls/1/inline-comments");

    // Only signed-in users can comment.
    app.post(&url)
        .json(json!({ "path": "README.md", "line": 2, "body": "hi" }))
        .await
        .assert_unauthorized();

    let body = format!("Nit here, @{} please check", owner.username);
    app.post(&url)
        .acting_as(&contributor)
        .json(json!({ "path": "README.md", "line": 2, "body": body }))
        .await
        .assert_redirect();

    let page = app
        .get(format!("{base}/pulls/1"))
        .acting_as(&owner)
        .await
        .assert_inertia();
    page.has_count("inline_comments", 1)
        .equals("inline_comments.0.path", "README.md")
        .equals("inline_comments.0.line", 2)
        .equals("inline_comments.0.author.username", contributor.username.clone())
        .equals("inline_comments.0.can_delete", true);
    assert!(
        page.prop("inline_comments.0.body_html")
            .and_then(|value| value.as_str())
            .is_some_and(|html| html.contains(&format!("/users/{}", owner.username)))
    );
    let mention = Notification::query()
        .filter(Notification::user_id.eq(owner.id) & Notification::kind.eq(NotificationKind::Mention))
        .count()
        .await?;
    assert!(mention >= 1, "the mentioned user gets a notification");

    // Paths outside the diff and lines without a new-side number are rejected.
    app.post(&url)
        .acting_as(&contributor)
        .json(json!({ "path": "nope.md", "line": 1, "body": "hi" }))
        .await
        .assert_status(422);
    app.post(&url)
        .acting_as(&contributor)
        .json(json!({ "path": "README.md", "line": 999, "body": "hi" }))
        .await
        .assert_status(422);
    app.post(&url)
        .acting_as(&contributor)
        .json(json!({ "path": "README.md", "line": 0, "body": "hi" }))
        .await
        .assert_status(422);

    // The commenter deletes their own comment; write access can delete others'.
    let comment_id = page
        .prop("inline_comments.0.id")
        .and_then(|value| value.as_u64())
        .expect("the comment id");
    app.delete(format!("{url}/{comment_id}"))
        .acting_as(&other)
        .await
        .assert_forbidden();
    app.delete(format!("{url}/999999"))
        .acting_as(&contributor)
        .await
        .assert_not_found();
    app.delete(format!("{url}/{comment_id}"))
        .acting_as(&contributor)
        .await
        .assert_redirect();
    app.get(format!("{base}/pulls/1"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("inline_comments", 0);

    app.post(&url)
        .acting_as(&contributor)
        .json(json!({ "path": "README.md", "line": 3, "body": "second" }))
        .await
        .assert_redirect();
    let second = PullRequestInlineComment::query()
        .filter(PullRequestInlineComment::pull_request_id.eq(pull.id))
        .order_by(PullRequestInlineComment::id.desc())
        .first()
        .await?
        .expect("the second comment exists");
    app.delete(format!("{url}/{}", second.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    // Closed pull requests take no new inline comments.
    let mut pull = pull;
    update!(pull {
        state: PullRequestState::Closed
    })
    .await?;
    app.post(&url)
        .acting_as(&contributor)
        .json(json!({ "path": "README.md", "line": 2, "body": "too late" }))
        .await
        .assert_status(422);
    let _ = repository;

    Ok(())
}

#[laravel::test]
async fn review_threads_can_be_resolved_and_reopened(app: Application) -> laravel::Result<()> {
    let Fixture {
        owner,
        contributor,
        other,
        repository: _,
        pull,
    } = fixture(&app).await?;
    let base = format!("/{}/forge", owner.username);
    app.post(format!("{base}/pulls/1/inline-comments"))
        .acting_as(&contributor)
        .json(json!({ "path": "README.md", "line": 2, "body": "nit" }))
        .await
        .assert_redirect();
    let comment = PullRequestInlineComment::query()
        .filter(PullRequestInlineComment::pull_request_id.eq(pull.id))
        .first()
        .await?
        .expect("the inline comment exists");
    let url = format!("{base}/pulls/1/inline-comments/{}/resolve", comment.id);

    // A user without write access who did not open the pull request cannot resolve.
    app.post(&url).acting_as(&other).await.assert_forbidden();
    app.delete(&url).acting_as(&other).await.assert_forbidden();

    // The pull request author and writers with access can resolve; the page reports it.
    app.post(&url).acting_as(&contributor).await.assert_redirect();
    let row = PullRequestInlineComment::first_where(PullRequestInlineComment::id.eq(comment.id))
        .await?
        .expect("the inline comment exists");
    assert!(row.resolved_at.is_some());
    assert_eq!(row.resolved_by_id, Some(contributor.id));
    let page = app
        .get(format!("{base}/pulls/1"))
        .acting_as(&owner)
        .await
        .assert_inertia();
    page.equals("inline_comments.0.resolved", true)
        .equals("inline_comments.0.can_resolve", true);

    // Reopening clears the resolution again.
    app.delete(&url).acting_as(&owner).await.assert_redirect();
    let row = PullRequestInlineComment::first_where(PullRequestInlineComment::id.eq(comment.id))
        .await?
        .expect("the inline comment exists");
    assert!(row.resolved_at.is_none());
    assert!(row.resolved_by_id.is_none());
    app.get(format!("{base}/pulls/1"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("inline_comments.0.resolved", false);

    // Unknown comments are 404.
    app.delete(format!("{base}/pulls/1/inline-comments/999999/resolve"))
        .acting_as(&owner)
        .await
        .assert_not_found();

    Ok(())
}
