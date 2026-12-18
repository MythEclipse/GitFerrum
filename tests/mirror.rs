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

#[laravel::test]
async fn a_mirror_syncs_from_a_git_url_and_the_sync_command_runs_configured_mirrors(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "remote-mirror").await?;
    let source_path = std::env::temp_dir().join(format!("gitferrum-url-mirror-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&source_path);
    let source = gix::init_bare(&source_path)?;
    let first = commit_file(&source, Vec::new(), "README.md", "first\n")?;
    set_ref(&source, "refs/heads/main", first)?;
    set_ref(&source, "refs/tags/v1", first)?;
    let url = format!("file://{}", source_path.display());

    // Only supported Git URLs are accepted as a remote source.
    app.patch(format!("/{}/remote-mirror/mirror", owner.username))
        .from(&format!("/{}/remote-mirror/settings", owner.username))
        .acting_as(&owner)
        .form([("source_path", "ext::sh -c evil".to_owned())])
        .await
        .assert_redirect_back_with_errors(&["source_path"]);

    app.patch(format!("/{}/remote-mirror/mirror", owner.username))
        .acting_as(&owner)
        .form([("source_path", url.clone())])
        .await
        .assert_redirect();
    let mirror = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
        .await?
        .expect("mirror stored");
    assert_eq!(mirror.source_path, url);

    // The scheduled sync command pulls branches and tags and learns the default branch.
    app.command("mirrors:sync")
        .await
        .assert_successful()
        .assert_error_output_contains("2 refs updated");
    let target = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    assert_eq!(target.find_reference("refs/heads/main")?.id().detach(), first);
    assert_eq!(target.find_reference("refs/tags/v1")?.id().detach(), first);
    let mirror = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
        .await?
        .expect("mirror stored");
    assert!(mirror.last_synced_at.is_some());
    assert!(mirror.last_error.is_none());
    let repository = Repository::first_where(Repository::id.eq(repository.id))
        .await?
        .expect("repository exists");
    assert_eq!(repository.default_branch, "main");
    assert!(repository.pushed_at.is_some());

    // Upstream deletes a tag and adds a branch: the next sync prunes and adds.
    let second = commit_file(&source, vec![first], "README.md", "second\n")?;
    set_ref(&source, "refs/heads/feature", second)?;
    source.find_reference("refs/tags/v1")?.delete()?;
    app.command("mirrors:sync").await.assert_successful();
    let target = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    assert_eq!(target.find_reference("refs/heads/feature")?.id().detach(), second);
    assert!(target.try_find_reference("refs/tags/v1")?.is_none());

    // A source that stops resolving records the error and fails the command.
    std::fs::rename(&source_path, source_path.with_extension("gone"))?;
    app.command("mirrors:sync").await.assert_failed();
    let mirror = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
        .await?
        .expect("mirror stored");
    assert!(mirror.last_error.is_some());
    let _ = std::fs::remove_dir_all(source_path.with_extension("gone"));

    Ok(())
}

#[laravel::test]
async fn mirrors_add_creates_a_repository_and_configures_its_mirror(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let source_path = std::env::temp_dir().join(format!("gitferrum-add-mirror-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&source_path);
    let source = gix::init_bare(&source_path)?;
    let first = commit_file(&source, Vec::new(), "README.md", "first\n")?;
    set_ref(&source, "refs/heads/trunk", first)?;
    let url = format!("file://{}", source_path.display());

    app.command(&format!(
        "mirrors:add {} added {} --visibility private",
        owner.username, url
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("configured");
    let repository = Repository::first_where(Repository::owner_id.eq(owner.id) & Repository::name.eq("added"))
        .await?
        .expect("repository created");
    assert_eq!(repository.visibility, Visibility::Private);
    let mirror = RepositoryMirror::first_where(RepositoryMirror::repository_id.eq(repository.id))
        .await?
        .expect("mirror stored");
    assert_eq!(mirror.source_path, url);

    app.command("mirrors:sync").await.assert_successful();
    let repository = Repository::first_where(Repository::id.eq(repository.id))
        .await?
        .expect("repository exists");
    assert_eq!(repository.default_branch, "trunk");
    let target = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    assert_eq!(target.find_reference("refs/heads/trunk")?.id().detach(), first);

    // Re-running the command for the same repository updates the mirror instead of failing.
    app.command(&format!("mirrors:add {} added {}", owner.username, url))
        .await
        .assert_successful();
    assert!(
        Repository::query()
            .filter(Repository::owner_id.eq(owner.id) & Repository::name.eq("added"))
            .count()
            .await?
            == 1
    );

    // An unsupported source is refused before any repository is created.
    app.command(&format!("mirrors:add {} refused ext::sh -c evil", owner.username))
        .await
        .assert_failed();
    assert!(
        Repository::query()
            .filter(Repository::owner_id.eq(owner.id) & Repository::name.eq("refused"))
            .count()
            .await?
            == 0
    );
    let _ = std::fs::remove_dir_all(&source_path);

    Ok(())
}
