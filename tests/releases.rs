use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{CollaboratorRole, Release, Repository, RepositoryCollaborator, User, Visibility};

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

/// Writes a single commit on `refs/heads/main` (the root commit when the branch is new) and
/// returns its id.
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
    let repository = bare_repository(owner, "forge").await?;
    let head = commit(&repository, "Initial commit")?;
    tag(&repository, "v1.0.0", head)?;
    tag(&repository, "v2.0.0", head)?;

    Ok(repository)
}

#[laravel::test]
async fn a_writer_publishes_a_release_for_an_existing_tag(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let writer = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = tagged_repository(&owner).await?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &writer,
        role: CollaboratorRole::Write,
    })
    .await?;
    let base = format!("/{}/forge", owner.username);

    app.get(format!("{base}/releases/new"))
        .acting_as(&writer)
        .await
        .assert_inertia()
        .component("Repositories/ReleaseNew")
        .equals("tags.0", "v1.0.0")
        .equals("tags.1", "v2.0.0");
    app.get(format!("{base}/releases/new"))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.post(format!("{base}/releases"))
        .acting_as(&reader)
        .json(json!({ "tag_name": "v1.0.0", "name": "Nope" }))
        .await
        .assert_forbidden();

    app.post(format!("{base}/releases"))
        .acting_as(&writer)
        .form([
            ("tag_name", "v1.0.0"),
            ("name", "First release"),
            ("body", "## Notes\n\n- one thing"),
        ])
        .await
        .assert_redirect();

    let release = Release::first_where(Release::repository_id.eq(repository.id))
        .await?
        .expect("the release exists");
    let show = format!("{base}/releases/{}", release.id);
    assert_eq!(release.tag_name, "v1.0.0");
    assert_eq!(release.name, "First release");
    assert_eq!(release.author_id, writer.id);
    assert!(!release.draft);
    assert!(!release.prerelease);
    assert!(release.published_at.is_some());

    app.get(format!("{base}/releases"))
        .await
        .assert_inertia()
        .component("Repositories/Releases")
        .has_count("releases", 1)
        .equals("releases.0.name", "First release")
        .equals("releases.0.tag_name", "v1.0.0")
        .equals("releases.0.draft", false);
    app.get(&show)
        .await
        .assert_inertia()
        .component("Repositories/ReleaseShow")
        .equals("release.name", "First release")
        .equals("release.tag_name", "v1.0.0")
        .equals("can_edit", false)
        .equals("can_admin", false);
    app.get(&show)
        .acting_as(&writer)
        .await
        .assert_inertia()
        .equals("can_edit", true);

    Ok(())
}

#[laravel::test]
async fn releases_need_an_existing_tag_and_a_unused_one(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = tagged_repository(&owner).await?;
    let base = format!("/{}/forge/releases", owner.username);

    app.post(&base)
        .acting_as(&owner)
        .from(&base)
        .form([("tag_name", "v9.9.9"), ("name", "Ghost")])
        .await
        .assert_redirect_back_with_errors(&["tag_name"]);
    app.post(&base)
        .acting_as(&owner)
        .from(&base)
        .form([("tag_name", "v1.0.0"), ("name", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.post(&base)
        .acting_as(&owner)
        .form([("tag_name", "v1.0.0"), ("name", "One")])
        .await
        .assert_redirect();
    app.post(&base)
        .acting_as(&owner)
        .from(&base)
        .form([("tag_name", "v1.0.0"), ("name", "Duplicate")])
        .await
        .assert_redirect_back_with_errors(&["tag_name"]);

    let releases = Release::query()
        .filter(Release::repository_id.eq(repository.id))
        .count()
        .await?;
    assert_eq!(releases, 1);

    app.post(&base)
        .acting_as(&owner)
        .form([("tag_name", "v2.0.0"), ("name", "Two"), ("prerelease", "true")])
        .await
        .assert_redirect();
    let second = Release::query()
        .filter(Release::tag_name.eq("v2.0.0"))
        .first()
        .await?
        .expect("the second release exists");
    assert!(second.prerelease);

    app.patch(format!("{base}/{}", second.id))
        .acting_as(&owner)
        .json(json!({ "tag_name": "v1.0.0", "name": "Two" }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn drafts_are_hidden_until_published(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = tagged_repository(&owner).await?;
    let base = format!("/{}/forge/releases", owner.username);

    app.post(&base)
        .acting_as(&owner)
        .form([("tag_name", "v1.0.0"), ("name", "Draft notes"), ("draft", "true")])
        .await
        .assert_redirect();
    let release = Release::first_where(Release::repository_id.eq(repository.id))
        .await?
        .expect("the draft exists");
    let show = format!("{base}/{}", release.id);
    assert!(release.draft);
    assert!(release.published_at.is_none());

    app.get(&base).await.assert_inertia().has_count("releases", 0);
    app.get(&show).await.assert_not_found();
    app.get(&base)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("releases", 1)
        .equals("releases.0.draft", true);
    app.get(&show)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("release.draft", true);

    app.patch(&show)
        .acting_as(&owner)
        .json(json!({
            "tag_name": "v1.0.0",
            "name": "Published notes",
            "draft": false,
        }))
        .await
        .assert_redirect_to(&show);
    let release = Release::first_where(Release::id.eq(release.id))
        .await?
        .expect("the release exists");
    assert!(!release.draft);
    assert!(release.published_at.is_some());
    app.get(&show)
        .await
        .assert_inertia()
        .equals("release.name", "Published notes");

    Ok(())
}

#[laravel::test]
async fn releases_can_be_edited_by_writers_and_deleted_by_admins(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let writer = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = tagged_repository(&owner).await?;
    for user in [&author, &writer] {
        create!(RepositoryCollaborator {
            repository: &repository,
            user: user,
            role: CollaboratorRole::Write,
        })
        .await?;
    }
    let base = format!("/{}/forge/releases", owner.username);

    app.post(&base)
        .acting_as(&author)
        .form([("tag_name", "v1.0.0"), ("name", "Initial notes")])
        .await
        .assert_redirect();
    let release = Release::first_where(Release::repository_id.eq(repository.id))
        .await?
        .expect("the release exists");
    let show = format!("{base}/{}", release.id);

    app.get(format!("{show}/edit"))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.patch(&show)
        .acting_as(&reader)
        .json(json!({ "tag_name": "v1.0.0", "name": "Hijacked" }))
        .await
        .assert_forbidden();
    app.get(format!("{show}/edit")).acting_as(&writer).await.assert_ok();
    app.patch(&show)
        .acting_as(&writer)
        .json(json!({
            "tag_name": "v1.0.0",
            "name": "Edited notes",
            "body": "Body",
            "prerelease": true,
        }))
        .await
        .assert_redirect_to(&show);
    let edited = Release::first_where(Release::id.eq(release.id))
        .await?
        .expect("the release exists");
    assert_eq!(edited.name, "Edited notes");
    assert!(edited.prerelease);

    app.delete(&show).acting_as(&writer).await.assert_forbidden();
    app.delete(&show).acting_as(&owner).await.assert_redirect();
    assert!(Release::first_where(Release::id.eq(release.id)).await?.is_none());
    app.get(&show).await.assert_not_found();

    Ok(())
}
