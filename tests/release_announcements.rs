use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{Notification, NotificationKind, Release, Repository, User, Visibility};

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

fn commit(repository: &Repository, message: &str) -> laravel::Result<ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let parent = engine::resolve_commit(&repo, "refs/heads/main")?;
    let blob = repo.write_blob(b"hello\n")?.detach();
    let tree = repo
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: gix::bstr::BString::from("README.md"),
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
    let name = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    let previous = match parent {
        Some(parent) => gix::refs::transaction::PreviousValue::MustExistAndMatch(parent.into()),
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

fn tag(repository: &Repository, name: &str, target: ObjectId) -> laravel::Result<()> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let full = gix::refs::FullName::try_from(format!("refs/tags/{name}")).unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        full,
        target,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "test tag",
    ))?;

    Ok(())
}

async fn tagged_repository(owner: &User) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let head = commit(&repository, "Initial commit")?;
    tag(&repository, "v1.0.0", head)?;
    tag(&repository, "v2.0.0", head)?;

    Ok(repository)
}

#[laravel::test]
async fn publishing_a_release_announces_it_to_watchers(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let _repository = tagged_repository(&alice).await?;
    let base = format!("/{}/forge", alice.username);
    app.post(format!("{base}/watch"))
        .acting_as(&bob)
        .await
        .assert_redirect();
    app.post(format!("{base}/watch"))
        .acting_as(&alice)
        .await
        .assert_redirect();

    // A draft announces nothing.
    app.post(format!("{base}/releases"))
        .acting_as(&alice)
        .form([
            ("tag_name", "v1.0.0"),
            ("name", "Draft one"),
            ("body", ""),
            ("draft", "true"),
        ])
        .await
        .assert_redirect();
    assert_eq!(
        Notification::query()
            .filter(Notification::kind.eq(NotificationKind::ReleasePublished))
            .count()
            .await?,
        0
    );

    // Publishing the draft notifies the watcher (not the acting owner, not non-watchers).
    let draft = Release::query()
        .order_by(Release::id.desc())
        .first()
        .await?
        .expect("the draft exists");
    app.patch(format!("{base}/releases/{}", draft.id))
        .acting_as(&alice)
        .json(json!({
            "tag_name": "v1.0.0",
            "name": "Release one",
            "body": "",
            "draft": false,
            "prerelease": false,
        }))
        .await
        .assert_redirect();
    let notifications = Notification::query()
        .filter(Notification::kind.eq(NotificationKind::ReleasePublished))
        .get()
        .await?;
    assert_eq!(notifications.len(), 1);
    let notification = &notifications[0];
    assert_eq!(notification.user_id, bob.id);
    assert_eq!(notification.actor_id, alice.id);
    assert_eq!(notification.subject, "Release one");
    assert_eq!(notification.url, format!("{base}/releases/{}", draft.id));
    assert!(notification.read_at.is_none());
    assert!(
        Notification::query()
            .filter(Notification::user_id.eq(carol.id))
            .count()
            .await?
            == 0
    );
    assert!(
        Notification::query()
            .filter(Notification::user_id.eq(alice.id))
            .count()
            .await?
            == 0
    );

    // Publishing directly also announces; the watcher sees the new kind on the notifications page.
    app.post(format!("{base}/releases"))
        .acting_as(&alice)
        .form([("tag_name", "v2.0.0"), ("name", "Release two"), ("body", "")])
        .await
        .assert_redirect();
    assert_eq!(
        Notification::query()
            .filter(Notification::kind.eq(NotificationKind::ReleasePublished) & Notification::user_id.eq(bob.id))
            .count()
            .await?,
        2
    );
    let page = app.get("/notifications").acting_as(&bob).await.assert_inertia();
    let rows = page
        .prop("notifications")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    assert!(
        rows.iter()
            .any(|row| row["kind"] == "release_published" && row["subject"] == "Release two"),
        "{rows:?}"
    );

    Ok(())
}
