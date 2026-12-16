use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{Repository, User, Visibility};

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

#[laravel::test]
async fn issue_timelines_list_opened_comments_and_the_close(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let _repository = repository(&alice, "forge").await?;
    let base = format!("/{}/forge", alice.username);

    app.post(format!("{base}/issues"))
        .acting_as(&alice)
        .form([("title", "First issue"), ("body", "details")])
        .await
        .assert_redirect();
    app.post(format!("{base}/issues/1/comments"))
        .acting_as(&bob)
        .form([("body", "a comment")])
        .await
        .assert_redirect();
    app.patch(format!("{base}/issues/1/state"))
        .acting_as(&alice)
        .json(json!({ "state": "closed" }))
        .await
        .assert_redirect();

    let page = app
        .get(format!("{base}/issues/1"))
        .acting_as(&alice)
        .await
        .assert_inertia();
    page.has_count("timeline", 3)
        .equals("timeline.0.kind", "opened")
        .equals("timeline.0.actor.username", alice.username.clone())
        .equals("timeline.1.kind", "comment")
        .equals("timeline.1.actor.username", bob.username.clone())
        .equals("timeline.2.kind", "closed")
        .equals("timeline.2.summary", "closed this issue");
    assert_eq!(page.prop("timeline.2.actor"), Some(&serde_json::Value::Null));
    assert!(
        page.prop("timeline.1.body_html")
            .and_then(|value| value.as_str())
            .is_some_and(|html| html.contains("a comment"))
    );

    Ok(())
}

#[laravel::test]
async fn pull_request_timelines_include_commits_reviews_and_the_merge(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = repository(&alice, "forge").await?;
    let base = format!("/{}/forge", alice.username);
    let main = commit(&repository, "refs/heads/main", None, "base.txt", "Initial commit")?;
    let feature = commit(
        &repository,
        "refs/heads/feature",
        Some(main),
        "feature.txt",
        "Add feature",
    )?;
    commit(&repository, "refs/heads/main", Some(main), "main.txt", "Main work")?;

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
    app.post(format!("{base}/pulls/1/comments"))
        .acting_as(&bob)
        .form([("body", "looks fine")])
        .await
        .assert_redirect();
    app.post(format!("{base}/pulls/1/reviews"))
        .acting_as(&bob)
        .json(json!({ "state": "approved", "body": "ship it" }))
        .await
        .assert_redirect();
    app.post(format!("{base}/pulls/1/merge"))
        .acting_as(&alice)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect();

    let page = app
        .get(format!("{base}/pulls/1"))
        .acting_as(&alice)
        .await
        .assert_inertia();
    page.has_count("timeline", 5)
        .equals("timeline.0.kind", "commit")
        .equals("timeline.0.reference", feature.to_string()[..7].to_owned())
        .equals("timeline.1.kind", "opened")
        .equals("timeline.1.actor.username", alice.username.clone())
        .equals("timeline.2.kind", "comment")
        .equals("timeline.2.actor.username", bob.username.clone())
        .equals("timeline.3.kind", "review")
        .equals("timeline.3.actor.username", bob.username.clone())
        .equals("timeline.3.summary", "approved this pull request")
        .equals("timeline.4.kind", "merged")
        .equals("timeline.4.actor.username", alice.username.clone())
        .equals("timeline.4.summary", "merged this pull request into main");

    Ok(())
}
