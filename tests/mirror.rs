use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{Repository, RepositoryMirror, User, Visibility};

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

fn commit_file(
    repo: &gix::Repository,
    parents: Vec<gix::hash::ObjectId>,
    name: &str,
    body: &str,
) -> laravel::Result<gix::hash::ObjectId> {
    let blob = repo.write_blob(body.as_bytes())?.detach();
    let tree = repo
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: gix::bstr::BString::from(name),
                oid: blob,
            }],
        })?
        .detach();
    let commit = repo
        .write_object(&gix::objs::Commit {
            tree,
            parents: parents.into(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: "commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();

    Ok(commit)
}

fn set_ref(repo: &gix::Repository, name: &str, id: gix::hash::ObjectId) -> laravel::Result<()> {
    let full = gix::refs::FullName::try_from(name).unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        full,
        gix::refs::Target::Object(id),
        gix::refs::transaction::PreviousValue::Any,
        "test",
    ))?;

    Ok(())
}

async fn bare_repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Private,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

#[laravel::test]
async fn a_mirror_syncs_branches_and_tags_from_a_local_bare_repository(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let repository = bare_repository(&owner, "mirrored").await?;
    let source_path = std::env::temp_dir().join(format!("gitferrum-mirror-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&source_path);
    let source = gix::init_bare(&source_path)?;
    let first = commit_file(&source, Vec::new(), "README.md", "first\n")?;
    set_ref(&source, "refs/heads/main", first)?;
    set_ref(&source, "refs/tags/v1", first)?;

    // Only administrators can configure or trigger the mirror.
    app.patch(format!("/{}/mirrored/mirror", owner.username))
        .acting_as(&outsider)
        .json(serde_json::json!({ "source_path": source_path.display().to_string() }))
        .await
        .assert_status(404);

    // A path that is not a bare repository is refused.
    app.patch(format!("/{}/mirrored/mirror", owner.username))
        .from(&format!("/{}/mirrored/settings", owner.username))
        .acting_as(&owner)
        .form([("source_path", "/definitely/not/a/repository".to_owned())])
        .await
        .assert_redirect_back_with_errors(&["source_path"]);

    app.patch(format!("/{}/mirrored/mirror", owner.username))
        .acting_as(&owner)
        .form([("source_path", source_path.display().to_string())])
        .await
        .assert_redirect();
    let mirror = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
        .await?
        .expect("mirror stored");
    assert_eq!(mirror.source_path, source_path.display().to_string());

    app.post(format!("/{}/mirrored/mirror/sync", owner.username))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let target = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    assert_eq!(target.find_reference("refs/heads/main")?.id().detach(), first);
    assert_eq!(target.find_reference("refs/tags/v1")?.id().detach(), first);
    let mirror = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
        .await?
        .expect("mirror stored");
    assert!(mirror.last_synced_at.is_some());
    assert!(mirror.last_error.is_none());

    // Upstream moves on: a new commit, a branch deletion and a new tag are mirrored.
    let second = commit_file(&source, vec![first], "README.md", "second\n")?;
    set_ref(&source, "refs/heads/main", second)?;
    set_ref(&source, "refs/heads/feature", second)?;
    source.find_reference("refs/tags/v1")?.delete()?;
    app.post(format!("/{}/mirrored/mirror/sync", owner.username))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let target = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    assert_eq!(target.find_reference("refs/heads/main")?.id().detach(), second);
    assert_eq!(target.find_reference("refs/heads/feature")?.id().detach(), second);
    assert!(target.try_find_reference("refs/tags/v1")?.is_none());

    // A source that disappears records the error on the mirror row.
    std::fs::rename(&source_path, source_path.with_extension("gone"))?;
    app.post(format!("/{}/mirrored/mirror/sync", owner.username))
        .acting_as(&owner)
        .await
        .assert_redirect();
    let mirror = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
        .await?
        .expect("mirror stored");
    assert!(mirror.last_error.is_some());
    let _ = std::fs::remove_dir_all(source_path.with_extension("gone"));

    // Removing the mirror deletes the configuration.
    app.delete(format!("/{}/mirrored/mirror", owner.username))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert!(
        RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
            .await?
            .is_none()
    );

    Ok(())
}
