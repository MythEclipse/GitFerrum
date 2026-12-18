use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{CollaboratorRole, Repository, RepositoryCollaborator, User, Visibility};

async fn repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

#[laravel::test]
async fn a_user_can_create_a_repository(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/repositories")
        .acting_as(&user)
        .form([("name", "forge"), ("description", "My forge"), ("visibility", "public")])
        .await
        .assert_redirect_to(format!("/{}/forge", user.username));

    let repository = Repository::first_where(Repository::name.eq("forge"))
        .await?
        .expect("the repository exists");
    assert_eq!(repository.description.as_deref(), Some("My forge"));
    assert_eq!(repository.default_branch, "main");

    let path = storage::repository_path(&storage::root(), repository.owner_id, repository.id);
    assert!(
        path.join("HEAD").is_file(),
        "the bare repository was initialized at {path:?}"
    );

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .has_count("repositories", 1);

    Ok(())
}

#[laravel::test]
async fn creating_a_repository_rejects_a_duplicate_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    repository(&user, "forge", Visibility::Public).await?;

    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/create")
        .form([("name", "forge"), ("description", ""), ("visibility", "public")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn guests_can_not_create_repositories(app: Application) {
    app.post("/repositories")
        .form([("name", "forge"), ("visibility", "public")])
        .await
        .assert_redirect_contains("/login");
}

#[laravel::test]
async fn a_public_repository_is_visible_to_everyone(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = repository(&owner, "forge", Visibility::Public).await?;
    let url = format!("/{}/{}", owner.username, repository.name);

    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show");
    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("can_admin", true);

    Ok(())
}

#[laravel::test]
async fn a_private_repository_is_hidden_from_other_users(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = repository(&owner, "secret", Visibility::Private).await?;
    let url = format!("/{}/{}", owner.username, repository.name);

    app.get(&url).acting_as(&owner).await.assert_ok();
    app.get(&url).acting_as(&other).await.assert_not_found();
    app.get(&url).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_repository_url_is_matched_case_insensitively(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = repository(&owner, "nodebb", Visibility::Public).await?;
    let base = format!("/{}/{}", owner.username, repository.name);

    // Repository names are stored lowercase but GitHub-style URLs are case-insensitive.
    app.get(format!("/{}/NodeBB", owner.username))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Show")
        .equals("repository.name", "nodebb");
    app.get(format!("/{}/NODEBB/branches", owner.username))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/Branches");
    app.get(format!("/{}/NodeBB/settings", owner.username))
        .acting_as(&owner)
        .await
        .assert_ok();
    app.get(format!("{base}/issues")).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_collaborator_can_see_a_private_repository(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let collaborator = User::factory().create().await?;
    let repository = repository(&owner, "secret", Visibility::Private).await?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &collaborator,
        role: CollaboratorRole::Write,
    })
    .await?;

    app.get(format!("/{}/{}", owner.username, repository.name))
        .acting_as(&collaborator)
        .await
        .assert_ok();

    app.get(format!("/{}/{}/settings", owner.username, repository.name))
        .acting_as(&collaborator)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_owner_can_update_repository_settings(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = repository(&owner, "forge", Visibility::Public).await?;
    let url = format!("/{}/{}/settings", owner.username, repository.name);

    app.patch(&url)
        .acting_as(&owner)
        .form([
            ("description", "Updated description"),
            ("visibility", "private"),
            ("default_branch", "main"),
        ])
        .await
        .assert_redirect();

    let updated = Repository::first_where(Repository::id.eq(repository.id))
        .await?
        .expect("the repository exists");
    assert_eq!(updated.description.as_deref(), Some("Updated description"));
    assert_eq!(updated.visibility, Visibility::Private);

    Ok(())
}

#[laravel::test]
async fn updating_a_repository_rejects_an_unknown_default_branch(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = repository(&owner, "forge", Visibility::Public).await?;
    let url = format!("/{}/{}/settings", owner.username, repository.name);

    // Only an empty repository accepts a new default branch without the branch existing.
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = repo.write_blob(b"hello")?.detach();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        gix::refs::FullName::try_from("refs/heads/main").unwrap(),
        blob,
        gix::refs::transaction::PreviousValue::Any,
        "test",
    ))?;

    app.patch(&url)
        .acting_as(&owner)
        .from(&url)
        .form([
            ("description", ""),
            ("visibility", "public"),
            ("default_branch", "does-not-exist"),
        ])
        .await
        .assert_redirect_back_with_errors(&["default_branch"]);

    Ok(())
}

#[laravel::test]
async fn a_non_owner_gets_not_found_from_the_settings_page(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = repository(&owner, "forge", Visibility::Public).await?;

    app.get(format!("/{}/{}/settings", owner.username, repository.name))
        .acting_as(&other)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_owner_can_add_and_remove_collaborators(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let collaborator = User::factory().create().await?;
    let repository = repository(&owner, "forge", Visibility::Private).await?;
    let base = format!("/{}/{}", owner.username, repository.name);

    app.post(format!("{base}/settings/collaborators"))
        .acting_as(&owner)
        .form([
            ("username", collaborator.username.clone()),
            ("role", "write".to_owned()),
        ])
        .await
        .assert_redirect();

    let row = RepositoryCollaborator::query()
        .filter(RepositoryCollaborator::repository_id.eq(repository.id))
        .first()
        .await?
        .expect("the collaborator was added");
    assert_eq!(row.user_id, collaborator.id);
    assert_eq!(row.role, CollaboratorRole::Write);

    app.get(&base).acting_as(&collaborator).await.assert_ok();

    app.delete(format!("{base}/settings/collaborators/{}", row.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert!(
        RepositoryCollaborator::query()
            .filter(RepositoryCollaborator::repository_id.eq(repository.id))
            .first()
            .await?
            .is_none()
    );
    app.get(&base).acting_as(&collaborator).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_owner_can_delete_a_repository(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = repository(&owner, "forge", Visibility::Public).await?;
    let path = storage::repository_path(&storage::root(), repository.owner_id, repository.id);

    app.delete(format!("/{}/{}", owner.username, repository.name))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/dashboard");

    assert!(
        Repository::first_where(Repository::id.eq(repository.id))
            .await?
            .is_none()
    );
    assert!(!path.exists(), "the bare repository is removed from {path:?}");

    Ok(())
}
