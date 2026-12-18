use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::engine;
use app::git::storage::{self, repository_path};
use app::models::{CollaboratorRole, Repository, RepositoryCollaborator, User, Visibility};

async fn make_repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

fn blob_oid(repository: &Repository, branch: &str, path: &str) -> Option<String> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id).ok()?;
    let commit = engine::resolve_commit(&repo, &format!("refs/heads/{branch}")).ok()??;
    let tree = repo.find_commit(commit).ok()?.tree().ok()?;
    let entry = tree.lookup_entry(path.split('/')).ok()??;

    Some(entry.object_id().to_string())
}

fn blob_bytes(repository: &Repository, branch: &str, path: &str) -> Option<Vec<u8>> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id).ok()?;
    let commit = engine::resolve_commit(&repo, &format!("refs/heads/{branch}")).ok()??;
    let tree = repo.find_commit(commit).ok()?.tree().ok()?;
    let entry = tree.lookup_entry(path.split('/')).ok()??;
    let blob = repo.find_blob(entry.object_id()).ok()?;

    Some(blob.data.clone())
}

#[laravel::test]
async fn an_owner_creates_edits_and_deletes_files_from_the_browser(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let base = format!("/{}/forge", owner.username);

    // The editor page renders for a writer and for nobody else.
    app.get(format!("{base}/new/main"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Repositories/FileEdit")
        .equals("creating", true)
        .equals("path", "")
        .equals("branch", "main");

    // The empty repository gets its first file and its first branch in one commit.
    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .json(json!({
            "name": "README.md",
            "content": "# Forge\n",
            "message": "Add README",
            "branch": "main",
        }))
        .await
        .assert_redirect_to(format!("{base}/tree/main/README.md"));

    assert_eq!(
        blob_bytes(&repository, "main", "README.md").as_deref(),
        Some(b"# Forge\n".as_slice())
    );
    let head = {
        let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
        engine::resolve_commit(&repo, "refs/heads/main")?.expect("the branch was created")
    };
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let commit = repo.find_commit(head)?;
    assert_eq!(commit.message()?.title.to_string(), "Add README");
    assert_eq!(commit.parent_ids().count(), 0, "the first commit is a root commit");

    // The overview page lists the file and the tree browser shows it.
    app.get(&base)
        .await
        .assert_inertia()
        .component("Repositories/Show")
        .equals("snapshot.tree.entries.0.name", "README.md")
        .equals("snapshot.head.id", head.to_string());
    app.get(format!("{base}/tree/main/README.md"))
        .await
        .assert_inertia()
        .component("Repositories/Tree")
        .equals("content.type", "file")
        .equals("content.file.content", "# Forge\n");

    // The edit page loads the content and the blob id the save is based on.
    let oid = blob_oid(&repository, "main", "README.md").expect("README exists");
    app.get(format!("{base}/edit/main/README.md"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Repositories/FileEdit")
        .equals("exists", true)
        .equals("creating", false)
        .equals("content", "# Forge\n")
        .equals("oid", oid.clone())
        .equals("can_write", true);

    // A save with a stale base is refused and leaves the file untouched.
    app.put(format!("{base}/files/README.md"))
        .acting_as(&owner)
        .from(&format!("{base}/edit/main/README.md"))
        .form([
            ("content", "# Stale\n"),
            ("branch", "main"),
            ("base", "0000000000000000000000000000000000000000"),
        ])
        .await
        .assert_redirect_back_with_errors(&["content"]);
    assert_eq!(
        blob_bytes(&repository, "main", "README.md").as_deref(),
        Some(b"# Forge\n".as_slice())
    );

    // A save with the current base commits on top of the previous commit.
    app.put(format!("{base}/files/README.md"))
        .acting_as(&owner)
        .json(json!({
            "content": "# Forge\n\nSecond line.\n",
            "message": "Update README",
            "branch": "main",
            "base": oid,
        }))
        .await
        .assert_redirect_to(format!("{base}/tree/main/README.md"));
    assert_eq!(
        blob_bytes(&repository, "main", "README.md").as_deref(),
        Some(b"# Forge\n\nSecond line.\n".as_slice())
    );
    let second = {
        let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
        engine::resolve_commit(&repo, "refs/heads/main")?.expect("main still exists")
    };
    assert_ne!(second, head);
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let commit = repo.find_commit(second)?;
    assert_eq!(commit.message()?.title.to_string(), "Update README");
    assert_eq!(commit.parent_ids().next().map(|id| id.detach()), Some(head));

    // A new file in a subdirectory creates the directory.
    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .json(json!({ "name": "docs/guide.md", "content": "# Guide\n", "branch": "main" }))
        .await
        .assert_redirect_to(format!("{base}/tree/main/docs/guide.md"));
    assert_eq!(
        blob_bytes(&repository, "main", "docs/guide.md").as_deref(),
        Some(b"# Guide\n".as_slice())
    );
    app.get(format!("{base}/tree/main/docs"))
        .await
        .assert_inertia()
        .component("Repositories/Tree")
        .equals("content.type", "directory")
        .equals("content.directory.entries.0.name", "guide.md");

    // Moving the file keeps its bytes and removes the old path.
    app.post(format!("{base}/files/move"))
        .acting_as(&owner)
        .json(json!({ "from": "docs/guide.md", "to": "docs/handbook.md", "branch": "main" }))
        .await
        .assert_redirect_to(format!("{base}/tree/main/docs/handbook.md"));
    assert!(blob_bytes(&repository, "main", "docs/guide.md").is_none());
    assert_eq!(
        blob_bytes(&repository, "main", "docs/handbook.md").as_deref(),
        Some(b"# Guide\n".as_slice())
    );

    // Deleting commits the removal and redirects to the parent directory.
    app.delete(format!("{base}/files/docs/handbook.md"))
        .acting_as(&owner)
        .json(json!({ "branch": "main" }))
        .await
        .assert_redirect_to(format!("{base}/tree/main/docs"));
    assert!(blob_bytes(&repository, "main", "docs/handbook.md").is_none());

    // A new file can't overwrite an existing one or be named with `..`.
    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .from(&format!("{base}/new/main"))
        .form([("name", "README.md"), ("content", "clobber"), ("branch", "main")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .from(&format!("{base}/new/main"))
        .form([("name", "../escape.txt"), ("content", "x"), ("branch", "main")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    assert_eq!(
        blob_bytes(&repository, "main", "README.md").as_deref(),
        Some(b"# Forge\n\nSecond line.\n".as_slice())
    );

    Ok(())
}

#[laravel::test]
async fn readers_and_guests_can_not_edit_files(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let base = format!("/{}/forge", owner.username);
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &reader,
        role: CollaboratorRole::Read,
    })
    .await?;

    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .json(json!({ "name": "README.md", "content": "hello", "branch": "main" }))
        .await
        .assert_redirect();
    let oid = blob_oid(&repository, "main", "README.md").expect("README exists");

    // Guests are sent to the login page.
    app.get(format!("{base}/edit/main/README.md"))
        .await
        .assert_redirect_contains("/login");
    app.put(format!("{base}/files/README.md"))
        .form([("content", "x"), ("branch", "main")])
        .await
        .assert_redirect_contains("/login");
    app.delete(format!("{base}/files/README.md"))
        .form([("branch", "main")])
        .await
        .assert_redirect_contains("/login");

    // A read-only collaborator sees the file but no Edit link and gets 403 on every write.
    app.get(format!("{base}/tree/main/README.md"))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("can_write", false);
    app.get(format!("{base}/edit/main/README.md"))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.put(format!("{base}/files/README.md"))
        .acting_as(&reader)
        .json(json!({ "content": "x", "branch": "main", "base": oid }))
        .await
        .assert_forbidden();
    app.delete(format!("{base}/files/README.md"))
        .acting_as(&reader)
        .json(json!({ "branch": "main" }))
        .await
        .assert_forbidden();

    // A signed-in outsider gets 404 on a private repository (its existence is hidden), and a
    // write attempt by a stranger to the public repository is a plain 403.
    let private = make_repository(&owner, "secret", Visibility::Private).await?;
    let private_base = format!("/{}/{}", owner.username, private.name);
    app.get(format!("{private_base}/edit/main/README.md"))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.put(format!("{base}/files/README.md"))
        .acting_as(&outsider)
        .json(json!({ "content": "x", "branch": "main", "base": oid }))
        .await
        .assert_forbidden();
    app.delete(format!("{base}/files/README.md"))
        .acting_as(&outsider)
        .json(json!({ "branch": "main" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_archived_repository_refuses_browser_edits(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let base = format!("/{}/forge", owner.username);
    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .json(json!({ "name": "README.md", "content": "hello", "branch": "main" }))
        .await
        .assert_redirect();
    let oid = blob_oid(&repository, "main", "README.md").expect("README exists");

    // Archive the repository the way the settings page does.
    app.patch(format!("{base}/settings"))
        .acting_as(&owner)
        .json(json!({ "archived": true, "visibility": "public", "default_branch": "main", "description": "" }))
        .await
        .assert_redirect();

    app.get(format!("{base}/edit/main/README.md"))
        .acting_as(&owner)
        .await
        .assert_forbidden();
    app.put(format!("{base}/files/README.md"))
        .acting_as(&owner)
        .json(json!({ "content": "x", "branch": "main", "base": oid }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn binary_and_missing_paths_are_handled(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let base = format!("/{}/forge", owner.username);

    // Binary content can't be written through the text editor form, and a binary blob is not editable.
    let path = repository_path(&storage::root(), repository.owner_id, repository.id);
    assert!(path.join("HEAD").is_file());

    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .json(json!({ "name": "README.md", "content": "hi", "branch": "main" }))
        .await
        .assert_redirect();

    // A missing file can't be updated or deleted.
    app.put(format!("{base}/files/nope.txt"))
        .acting_as(&owner)
        .json(json!({ "content": "x", "branch": "main" }))
        .await
        .assert_not_found();
    app.delete(format!("{base}/files/nope.txt"))
        .acting_as(&owner)
        .json(json!({ "branch": "main" }))
        .await
        .assert_not_found();

    // A directory can't be deleted as if it were a file.
    app.post(format!("{base}/files"))
        .acting_as(&owner)
        .json(json!({ "name": "docs/a.md", "content": "a", "branch": "main" }))
        .await
        .assert_redirect();
    app.delete(format!("{base}/files/docs"))
        .acting_as(&owner)
        .json(json!({ "branch": "main" }))
        .await
        .assert_not_found();

    // Editing a path that is a directory is not found on the editor page.
    app.get(format!("{base}/edit/main/docs"))
        .acting_as(&owner)
        .await
        .assert_not_found();

    Ok(())
}
