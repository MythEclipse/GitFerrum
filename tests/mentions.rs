use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{Notification, NotificationKind, Repository, User, Visibility};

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

async fn bare_repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

/// Writes one commit with `README.md` and points `reference` at it (its parent when given).
fn commit(
    repository: &Repository,
    reference: &str,
    parent: Option<ObjectId>,
    content: &str,
) -> laravel::Result<ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = repo.write_blob(content.as_bytes())?.detach();
    let tree = repo
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: "README.md".into(),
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
            message: "Commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        gix::refs::FullName::try_from(reference.to_owned()).unwrap(),
        id,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "test commit",
    ))?;

    Ok(id)
}

fn mentions_for(user: &User) -> impl std::future::Future<Output = laravel::Result<Vec<Notification>>> {
    let user_id = user.id;
    async move {
        Notification::query()
            .filter(Notification::user_id.eq(user_id) & Notification::kind.eq(NotificationKind::Mention))
            .order_by(Notification::id)
            .get()
            .await
    }
}

#[laravel::test]
async fn issue_bodies_link_mentions_and_references_and_notify_mentioned_users(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = bare_repository(&alice, "forge").await?;
    let base = format!("/{}/forge", alice.username);

    app.post(format!("{base}/issues"))
        .acting_as(&bob)
        .form([("title", "First"), ("body", "nothing here")])
        .await
        .assert_redirect();
    app.post(format!("{base}/issues"))
        .acting_as(&alice)
        .form([("title", "Second"), ("body", "plain")])
        .await
        .assert_redirect();
    let body = format!(
        "Thanks @{}, see #2, #1, #99 and @nobody or @{}, mail dev@example.com",
        alice.username, bob.username
    );
    app.post(format!("{base}/issues"))
        .acting_as(&bob)
        .form([("title", "Look here"), ("body", body.as_str())])
        .await
        .assert_redirect();

    let page = app
        .get(format!("{base}/issues/3"))
        .acting_as(&bob)
        .await
        .assert_inertia();
    page.equals("issue.title", "Look here");
    let body_html = page
        .prop("issue.body_html")
        .and_then(|value| value.as_str())
        .expect("the issue body is rendered")
        .to_owned();
    assert!(
        body_html.contains(&format!("href=\"/users/{}\"", alice.username)),
        "{body_html}"
    );
    assert!(body_html.contains(&format!(">@{}<", alice.username)), "{body_html}");
    assert!(body_html.contains(&format!("href=\"{base}/issues/2\"")), "{body_html}");
    assert!(body_html.contains(&format!("href=\"{base}/issues/1\"")), "{body_html}");
    assert!(body_html.contains(">#2<"), "{body_html}");
    assert!(!body_html.contains("/issues/99"), "{body_html}");
    assert!(!body_html.contains("/users/nobody"), "{body_html}");
    assert!(
        body_html.contains(&format!("href=\"/users/{}\"", bob.username)),
        "a self-mention is linked too: {body_html}"
    );

    let notified = mentions_for(&alice).await?;
    assert_eq!(notified.len(), 1);
    assert_eq!(notified[0].subject, "Look here");
    assert_eq!(notified[0].actor_id, bob.id);
    assert_eq!(notified[0].url, format!("{base}/issues/3"));
    assert!(mentions_for(&bob).await?.is_empty(), "self-mentions notify nobody");

    app.post(format!("{base}/issues/1/comments"))
        .acting_as(&alice)
        .form([("body", format!("cc @{} about #2", bob.username))])
        .await
        .assert_redirect();
    let notified = mentions_for(&bob).await?;
    assert_eq!(notified.len(), 1);
    assert_eq!(notified[0].url, format!("{base}/issues/1"));
    assert_eq!(notified[0].subject, "First");
    let comments_html = app
        .get(format!("{base}/issues/1"))
        .acting_as(&bob)
        .await
        .assert_inertia()
        .prop("comments.0.body_html")
        .and_then(|value| value.as_str())
        .expect("the comment is rendered")
        .to_owned();
    assert!(
        comments_html.contains(&format!("href=\"/users/{}\"", bob.username)),
        "{comments_html}"
    );
    assert!(
        comments_html.contains(&format!("href=\"{base}/issues/2\"")),
        "{comments_html}"
    );

    let _ = repository;

    Ok(())
}

#[laravel::test]
async fn pull_request_bodies_and_comments_link_mentions_and_references(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = bare_repository(&alice, "forge").await?;
    let base = format!("/{}/forge", alice.username);
    let main = commit(&repository, "refs/heads/main", None, "base\n")?;
    commit(&repository, "refs/heads/feature", Some(main), "feature\n")?;

    let pull_body = format!("Hi @{}, this fixes #1", bob.username);
    app.post(format!("{base}/pulls"))
        .acting_as(&alice)
        .form([
            ("title", "Add feature"),
            ("body", pull_body.as_str()),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect();

    let notified = mentions_for(&bob).await?;
    assert_eq!(notified.len(), 1);
    assert_eq!(notified[0].subject, "Add feature");
    assert_eq!(notified[0].url, format!("{base}/pulls/1"));
    let body_html = app
        .get(format!("{base}/pulls/1"))
        .acting_as(&bob)
        .await
        .assert_inertia()
        .prop("pull_request.body_html")
        .and_then(|value| value.as_str())
        .expect("the pull request body is rendered")
        .to_owned();
    assert!(
        body_html.contains(&format!("href=\"/users/{}\"", bob.username)),
        "{body_html}"
    );
    assert!(
        body_html.contains(&format!("href=\"{base}/pulls/1\"")),
        "a number without an issue links to the pull request: {body_html}"
    );

    app.post(format!("{base}/pulls/1/comments"))
        .acting_as(&alice)
        .form([("body", format!("ping @{} again", bob.username))])
        .await
        .assert_redirect();
    assert_eq!(mentions_for(&bob).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn code_spans_and_unknown_names_are_left_alone(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let _repository = bare_repository(&alice, "forge").await?;
    let base = format!("/{}/forge", alice.username);

    let code_body = format!(
        "`@{}` and `#1`\n\n```\n@{}\n#1\n```\n\nmail dev@example.com",
        bob.username, bob.username
    );
    app.post(format!("{base}/issues"))
        .acting_as(&alice)
        .form([("title", "Code"), ("body", code_body.as_str())])
        .await
        .assert_redirect();

    assert!(mentions_for(&bob).await?.is_empty());
    let body_html = app
        .get(format!("{base}/issues/1"))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .prop("issue.body_html")
        .and_then(|value| value.as_str())
        .expect("the issue body is rendered")
        .to_owned();
    assert!(!body_html.contains(&format!("/users/{}", bob.username)), "{body_html}");
    assert!(!body_html.contains(&format!("{base}/issues/1")), "{body_html}");

    Ok(())
}
