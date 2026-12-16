use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{Notification, NotificationKind, PullRequest, PullRequestReviewer, Repository, User, Visibility};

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

async fn repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

fn commit(
    repository: &Repository,
    reference: &str,
    parent: Option<ObjectId>,
    filename: &str,
    message: &str,
) -> laravel::Result<ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = repo.write_blob(format!("{message}\n").as_bytes())?.detach();
    let tree = repo
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: filename.into(),
                oid: blob,
            }],
        })?
        .detach();
    let id = repo
        .write_object(&gix::objs::Commit {
            tree,
            parents: parent.into_iter().collect(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: format!("{message}\n").into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let previous = match repo.try_find_reference(reference)? {
        Some(existing) => {
            let current = existing.id().detach();
            assert_eq!(Some(current), parent, "updating {reference} must extend its head");
            gix::refs::transaction::PreviousValue::MustExistAndMatch(current.into())
        }
        None => gix::refs::transaction::PreviousValue::MustNotExist,
    };
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        gix::refs::FullName::try_from(reference.to_owned()).unwrap(),
        id,
        previous,
        "test commit",
    ))?;

    Ok(id)
}

async fn pull_id(repository: &Repository) -> laravel::Result<u64> {
    Ok(
        PullRequest::first_where(PullRequest::repository_id.eq(repository.id) & PullRequest::number.eq(1))
            .await?
            .expect("pull request #1 exists")
            .id,
    )
}

/// A repository with `main` and `feature` branches and pull request #1 open from feature to main.
async fn repository_with_pull(owner: &User) -> laravel::Result<(Repository, String)> {
    let repository = repository(owner, "forge").await?;
    let main = commit(&repository, "refs/heads/main", None, "base.txt", "Initial commit")?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(main),
        "feature.txt",
        "Add feature",
    )?;

    Ok((repository, format!("/{}/forge/pulls/1", owner.username)))
}

#[laravel::test]
async fn author_requests_a_reviewer_and_the_reviewer_is_notified(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let (repository, _) = repository_with_pull(&alice).await?;
    let base = format!("/{}/forge", alice.username);

    app.post(format!("{base}/pulls"))
        .acting_as(&alice)
        .form([
            ("title", "Add feature"),
            ("body", "body"),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect();

    // Guests can't ask for reviewers; a writer who isn't the author can.
    app.post(format!("{base}/pulls/1/reviewers"))
        .json(json!({ "username": bob.username }))
        .await
        .assert_unauthorized();
    let writer = User::factory().create().await?;
    create!(app::models::RepositoryCollaborator {
        repository: &repository,
        user: &writer,
        role: app::models::CollaboratorRole::Write,
    })
    .await?;
    let outsider = User::factory().create().await?;
    app.post(format!("{base}/pulls/1/reviewers"))
        .acting_as(&outsider)
        .json(json!({ "username": bob.username }))
        .await
        .assert_forbidden();

    // Unknown user and the pull request author are rejected.
    app.post(format!("{base}/pulls/1/reviewers"))
        .acting_as(&alice)
        .json(json!({ "username": "no-such-person" }))
        .await
        .assert_status(422);
    app.post(format!("{base}/pulls/1/reviewers"))
        .acting_as(&alice)
        .json(json!({ "username": alice.username }))
        .await
        .assert_status(422);

    app.post(format!("{base}/pulls/1/reviewers"))
        .acting_as(&writer)
        .json(json!({ "username": bob.username }))
        .await
        .assert_redirect();

    let pull = pull_id(&repository).await?;
    let rows = PullRequestReviewer::query()
        .filter(PullRequestReviewer::pull_request_id.eq(pull))
        .get()
        .await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].user_id, bob.id);
    assert_eq!(rows[0].requested_by_id, writer.id);

    let notified = Notification::query()
        .filter(Notification::user_id.eq(bob.id) & Notification::kind.eq(NotificationKind::ReviewRequested))
        .get()
        .await?;
    assert_eq!(notified.len(), 1);
    assert_eq!(notified[0].subject, "Add feature");
    assert_eq!(notified[0].url, format!("{base}/pulls/1"));
    assert_eq!(notified[0].actor_id, writer.id);

    // Asking again is a validation error, not a second row.
    app.post(format!("{base}/pulls/1/reviewers"))
        .acting_as(&alice)
        .json(json!({ "username": bob.username }))
        .await
        .assert_status(422);
    assert_eq!(
        PullRequestReviewer::query()
            .filter(PullRequestReviewer::pull_request_id.eq(pull))
            .count()
            .await?,
        1
    );

    let page = app
        .get(format!("{base}/pulls/1"))
        .acting_as(&alice)
        .await
        .assert_inertia();
    page.has_count("reviewers", 1)
        .equals("reviewers.0.user.username", bob.username.clone())
        .equals("reviewers.0.requested_by.username", writer.username.clone())
        .equals("can_request_reviewers", true);

    Ok(())
}

#[laravel::test]
async fn submitting_a_review_clears_the_request_and_removing_one_is_possible(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let (repository, _) = repository_with_pull(&alice).await?;
    let base = format!("/{}/forge", alice.username);
    app.post(format!("{base}/pulls"))
        .acting_as(&alice)
        .form([
            ("title", "Add feature"),
            ("body", "body"),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect();

    for reviewer in [&bob, &carol] {
        app.post(format!("{base}/pulls/1/reviewers"))
            .acting_as(&alice)
            .json(json!({ "username": reviewer.username }))
            .await
            .assert_redirect();
    }
    let pull = pull_id(&repository).await?;
    assert_eq!(
        PullRequestReviewer::query()
            .filter(PullRequestReviewer::pull_request_id.eq(pull))
            .count()
            .await?,
        2
    );

    // Bob submits a review: his request is gone, Carol's stays.
    app.post(format!("{base}/pulls/1/reviews"))
        .acting_as(&bob)
        .json(json!({ "state": "approved", "body": "looks good" }))
        .await
        .assert_redirect();
    let remaining = PullRequestReviewer::query()
        .filter(PullRequestReviewer::pull_request_id.eq(pull))
        .get()
        .await?;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].user_id, carol.id);

    // The author can drop the remaining request; an outsider can't.
    app.delete(format!("{base}/pulls/1/reviewers/{}", carol.username))
        .acting_as(&bob)
        .await
        .assert_forbidden();
    app.delete(format!("{base}/pulls/1/reviewers/{}", carol.username))
        .acting_as(&alice)
        .await
        .assert_redirect();
    assert!(
        PullRequestReviewer::query()
            .filter(PullRequestReviewer::pull_request_id.eq(pull))
            .get()
            .await?
            .is_empty()
    );
    app.delete(format!("{base}/pulls/1/reviewers/{}", carol.username))
        .acting_as(&alice)
        .await
        .assert_not_found();

    // Closed pull requests take no new reviewers.
    app.patch(format!("{base}/pulls/1/state"))
        .acting_as(&alice)
        .json(json!({ "state": "closed" }))
        .await
        .assert_redirect();
    app.post(format!("{base}/pulls/1/reviewers"))
        .acting_as(&alice)
        .json(json!({ "username": bob.username }))
        .await
        .assert_status(422);

    Ok(())
}
