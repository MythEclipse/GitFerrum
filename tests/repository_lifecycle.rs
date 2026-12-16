use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{
    CollaboratorRole, Repository, RepositoryCollaborator, RepositoryFork, RepositoryTopic, User, Visibility,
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

async fn bare_repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

/// Writes a commit on `refs/heads/main` (root commit when the branch is new) and returns its id.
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

fn head(repository: &Repository, owner_id: u64) -> laravel::Result<Option<ObjectId>> {
    let repo = engine::open(&storage::root(), owner_id, repository.id)?;

    Ok(engine::resolve_commit(&repo, "refs/heads/main")?)
}

#[laravel::test]
async fn renaming_a_repository_moves_its_urls(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let admin = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    commit(&repository, "Initial commit")?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &admin,
        role: CollaboratorRole::Admin,
    })
    .await?;

    app.patch(format!("/{}/forge/rename", owner.username))
        .acting_as(&reader)
        .json(json!({ "name": "stolen" }))
        .await
        .assert_not_found();

    app.patch(format!("/{}/forge/rename", owner.username))
        .acting_as(&admin)
        .json(json!({ "name": "Bad Name" }))
        .await
        .assert_status(422);

    app.patch(format!("/{}/forge/rename", owner.username))
        .acting_as(&admin)
        .json(json!({ "name": "ironforge" }))
        .await
        .assert_redirect_to(&format!("/{}/ironforge", owner.username));

    let renamed = Repository::first_where(Repository::id.eq(repository.id))
        .await?
        .expect("the repository exists");
    assert_eq!(renamed.name, "ironforge");
    app.get(format!("/{}/ironforge", owner.username)).await.assert_ok();
    app.get(format!("/{}/forge", owner.username)).await.assert_not_found();

    let _other = bare_repository(&owner, "other", Visibility::Public).await?;
    let settings_page = format!("/{}/ironforge/settings", owner.username);
    app.patch(format!("/{}/ironforge/rename", owner.username))
        .acting_as(&owner)
        .from(&settings_page)
        .form([("name", "other")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn forking_copies_the_git_data_into_your_account(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let forker = User::factory().create().await?;
    let source = bare_repository(&owner, "forge", Visibility::Public).await?;
    let source_head = commit(&source, "Initial commit")?;
    let secret = bare_repository(&owner, "secret", Visibility::Private).await?;
    commit(&secret, "Private work")?;

    app.post(format!("/{}/forge/fork", owner.username))
        .await
        .assert_redirect_contains("/login");
    app.post(format!("/{}/secret/fork", owner.username))
        .acting_as(&forker)
        .await
        .assert_not_found();

    app.post(format!("/{}/forge/fork", owner.username))
        .acting_as(&forker)
        .await
        .assert_redirect_to(&format!("/{}/forge", forker.username));

    let fork = Repository::first_where(Repository::owner_id.eq(forker.id) & Repository::name.eq("forge"))
        .await?
        .expect("the fork exists");
    assert_eq!(fork.visibility, Visibility::Public);
    assert_eq!(head(&fork, forker.id)?, Some(source_head));
    let record = RepositoryFork::first_where(RepositoryFork::repository_id.eq(fork.id))
        .await?
        .expect("the fork is recorded");
    assert_eq!(record.source_repository_id, Some(source.id));

    app.get(format!("/{}/forge", forker.username))
        .acting_as(&forker)
        .await
        .assert_inertia()
        .component("Repositories/Show")
        .equals("forked_from.name", "forge")
        .equals("forked_from.owner.username", owner.username.clone())
        .equals("forked_from.url", format!("/{}/forge", owner.username));

    app.post(format!("/{}/forge/fork", owner.username))
        .acting_as(&forker)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn transferring_moves_ownership_and_storage(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let target = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Private).await?;
    let repository_head = commit(&repository, "Initial commit")?;
    let old_path = storage::repository_path(&storage::root(), owner.id, repository.id);

    app.post(format!("/{}/forge/transfer", owner.username))
        .acting_as(&stranger)
        .json(json!({ "username": target.username }))
        .await
        .assert_forbidden();

    app.post(format!("/{}/forge/transfer", owner.username))
        .acting_as(&owner)
        .json(json!({ "username": owner.username }))
        .await
        .assert_status(422);
    app.post(format!("/{}/forge/transfer", owner.username))
        .acting_as(&owner)
        .json(json!({ "username": "nobody-here" }))
        .await
        .assert_status(422);

    let taken = bare_repository(&target, "forge", Visibility::Public).await?;
    let _ = taken;
    app.post(format!("/{}/forge/transfer", owner.username))
        .acting_as(&owner)
        .json(json!({ "username": target.username }))
        .await
        .assert_status(422);
    let taken_id = taken.id;
    taken.delete().await?;
    engine::remove(&storage::root(), target.id, taken_id)?;

    app.post(format!("/{}/forge/transfer", owner.username))
        .acting_as(&owner)
        .json(json!({ "username": target.username }))
        .await
        .assert_redirect_to(&format!("/{}/forge", target.username));

    let moved = Repository::first_where(Repository::id.eq(repository.id))
        .await?
        .expect("the repository exists");
    assert_eq!(moved.owner_id, target.id);
    assert!(!old_path.exists(), "the old storage directory is gone");
    assert_eq!(head(&moved, target.id)?, Some(repository_head));

    app.get(format!("/{}/forge", target.username))
        .acting_as(&target)
        .await
        .assert_inertia()
        .equals("repository.name", "forge");
    app.get(format!("/{}/forge", owner.username))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.patch(format!("/{}/forge/settings", target.username))
        .acting_as(&owner)
        .json(json!({
            "description": "hijack",
            "visibility": "private",
            "default_branch": "main",
        }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn topics_are_saved_normalized_and_validated(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    commit(&repository, "Initial commit")?;
    let settings = format!("/{}/forge/settings", owner.username);

    app.patch(&settings)
        .acting_as(&owner)
        .json(json!({
            "description": "Forge",
            "visibility": "public",
            "default_branch": "main",
            "archived": false,
            "topics": ["Rust", "Git ", "rust", "self-hosted"],
        }))
        .await
        .assert_redirect();

    let topics: Vec<String> = RepositoryTopic::query()
        .filter(RepositoryTopic::repository_id.eq(repository.id))
        .order_by(RepositoryTopic::name)
        .get()
        .await?
        .into_iter()
        .map(|topic| topic.name)
        .collect();
    assert_eq!(topics, vec!["git", "rust", "self-hosted"]);
    app.get(format!("/{}/forge", owner.username))
        .await
        .assert_inertia()
        .has_count("topics", 3)
        .equals("topics.0", "git")
        .equals("topics.2", "self-hosted");

    app.patch(&settings)
        .acting_as(&owner)
        .json(json!({
            "description": "Forge",
            "visibility": "public",
            "default_branch": "main",
            "topics": ["bad topic"],
        }))
        .await
        .assert_status(422);

    let many: Vec<String> = (0..21).map(|index| format!("topic-{index}")).collect();
    app.patch(&settings)
        .acting_as(&owner)
        .json(json!({
            "description": "Forge",
            "visibility": "public",
            "default_branch": "main",
            "topics": many,
        }))
        .await
        .assert_status(422);

    app.patch(&settings)
        .acting_as(&owner)
        .json(json!({
            "description": "Forge",
            "visibility": "public",
            "default_branch": "main",
            "topics": [],
        }))
        .await
        .assert_redirect();
    assert_eq!(
        RepositoryTopic::query()
            .filter(RepositoryTopic::repository_id.eq(repository.id))
            .count()
            .await?,
        0
    );

    Ok(())
}
