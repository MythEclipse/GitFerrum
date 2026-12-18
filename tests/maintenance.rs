use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, lfs as lfs_store, storage};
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

/// Writes a root commit on `refs/heads/main` with one blob `README.md`; returns the commit and
/// the blob id so tests can corrupt a specific loose object.
fn commit(repository: &Repository, message: &str) -> laravel::Result<(ObjectId, ObjectId)> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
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
    let commit = repo
        .write_object(&gix::objs::Commit {
            tree,
            parents: Default::default(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: format!("{message}\n").into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let name = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        name,
        commit,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "test commit",
    ))?;

    Ok((commit, blob))
}

fn loose_object_path(repository: &Repository, id: ObjectId) -> std::path::PathBuf {
    let hex = id.to_string();
    storage::repository_path(&storage::root(), repository.owner_id, repository.id)
        .join("objects")
        .join(&hex[..2])
        .join(&hex[2..])
}

#[laravel::test]
async fn integrity_check_reports_clean_and_broken_repositories(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge").await?;
    let (_commit, blob) = commit(&repository, "Initial commit")?;

    let check_one = format!("integrity:check --repository {}", repository.id);
    let expected_line = format!(
        "ok      #{} forge: 1 refs, 3 objects (1 commits, 1 trees, 1 blobs, 0 tags)",
        repository.id
    );
    app.command(&check_one)
        .await
        .assert_successful()
        .assert_output_contains(&expected_line)
        .assert_error_output_contains("Checked 1 repositories.");

    app.command("integrity:check")
        .await
        .assert_successful()
        .assert_error_output_contains("Checked");

    std::fs::remove_file(loose_object_path(&repository, blob))?;
    let broken_line = format!("broken  #{} forge:", repository.id);
    let blob_text = blob.to_string();
    app.command(&check_one)
        .await
        .assert_failed()
        .assert_output_contains(&broken_line)
        .assert_error_output_contains(&blob_text);

    Ok(())
}

fn backup_directory(repository: &Repository) -> std::path::PathBuf {
    // Tests run in parallel and each gets its own isolated database, so repository ids repeat
    // (every test's first repository is #1). The nanosecond clock keeps each test's directory
    // distinct even when the process id and repository id are the same.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let directory = std::env::temp_dir().join(format!(
        "gitferrum-backup-{}-{}-{nanos}",
        std::process::id(),
        repository.id
    ));
    let _ = std::fs::remove_dir_all(&directory);
    directory
}

#[laravel::test]
async fn backups_copy_verify_and_restore_git_and_lfs_data(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge").await?;
    let (commit_id, _blob) = commit(&repository, "Initial commit")?;
    let lfs_bytes = b"payload inside the backup\n";
    let oid = lfs_store::oid_of(lfs_bytes);
    lfs_store::store(&storage::root(), repository.id, &oid, lfs_bytes)?;

    let root = storage::root();
    let repository_relative = format!("users/{}/{}.git", owner.id, repository.id);
    let lfs_relative = format!("lfs/{}/{}/{}", repository.id, &oid[..2], oid);
    let backup = backup_directory(&repository);
    let backup_text = backup.to_string_lossy().into_owned();

    let create_command = format!("backup:create {backup_text} --repository {}", repository.id);
    app.command(&create_command)
        .await
        .assert_successful()
        .assert_error_output_contains("Backed up 1 repositories");

    let manifest = std::fs::read_to_string(backup.join("gitferrum-backup.json"))?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest)?;
    assert_eq!(manifest["format"], 1);
    let paths: Vec<&str> = manifest["files"]
        .as_array()
        .expect("files is an array")
        .iter()
        .map(|file| file["path"].as_str().unwrap_or_default())
        .collect();
    assert!(paths.contains(&format!("{repository_relative}/HEAD").as_str()));
    assert!(paths.contains(&lfs_relative.as_str()));
    assert!(backup.join(&repository_relative).join("HEAD").is_file());
    assert_eq!(std::fs::read(backup.join(&lfs_relative))?, lfs_bytes);

    let verify_command = format!("backup:verify {backup_text}");
    app.command(&verify_command)
        .await
        .assert_successful()
        .assert_error_output_contains("files verified.");

    let backed_up = backup.join(&repository_relative).join("HEAD");
    let original = std::fs::read(&backed_up)?;
    std::fs::write(&backed_up, b"tampered")?;
    app.command(&verify_command)
        .await
        .assert_failed()
        .assert_error_output_contains("size changed: ");
    std::fs::write(&backed_up, original)?;
    app.command(&verify_command).await.assert_successful();

    std::fs::remove_dir_all(storage::repository_path(&root, owner.id, repository.id))?;
    std::fs::remove_dir_all(root.join("lfs").join(repository.id.to_string()))?;
    assert!(engine::open(&root, owner.id, repository.id).is_err());

    let restore_command = format!("backup:restore {backup_text}");
    app.command(&restore_command)
        .await
        .assert_successful()
        .assert_error_output_contains("Restored");
    let restored = engine::open(&root, owner.id, repository.id)?;
    assert_eq!(engine::resolve_commit(&restored, "refs/heads/main")?, Some(commit_id));
    assert_eq!(std::fs::read(root.join(&lfs_relative))?, lfs_bytes);

    app.command(&restore_command)
        .await
        .assert_successful()
        .assert_error_output_contains("Restored 0 files");

    std::fs::write(
        storage::repository_path(&root, owner.id, repository.id).join("HEAD"),
        b"garbage",
    )?;
    app.command(&restore_command)
        .await
        .assert_failed()
        .assert_error_output_contains("would overwrite a different file");
    let _ = std::fs::remove_dir_all(&backup);

    Ok(())
}

#[laravel::test]
async fn repo_prune_removes_only_unreachable_loose_objects(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge").await?;
    let (commit_id, blob_id) = commit(&repository, "Initial")?;
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let orphan = repo.write_blob(b"nobody points at this\n")?.detach();
    let objects = repo.path().join("objects");
    let loose_path = |id: &ObjectId| {
        let hex = id.to_string();
        objects.join(&hex[..2]).join(&hex[2..])
    };
    assert!(loose_path(&orphan).is_file());

    let dry_run = format!("repo:prune --repository {} --dry-run", repository.id);
    app.command(&dry_run)
        .await
        .assert_successful()
        .assert_output_contains("would remove")
        .assert_output_contains(orphan.to_string().as_str());
    assert!(loose_path(&orphan).is_file(), "a dry run deletes nothing");

    let prune = format!("repo:prune --repository {}", repository.id);
    app.command(&prune)
        .await
        .assert_successful()
        .assert_error_output_contains("removed 1 unreachable loose object(s)");
    assert!(!loose_path(&orphan).exists());
    assert!(loose_path(&blob_id).is_file());
    assert!(loose_path(&commit_id).is_file());
    assert!(repo.find_object(commit_id).is_ok());

    app.command(&prune)
        .await
        .assert_successful()
        .assert_error_output_contains("no unreachable loose objects");

    Ok(())
}

#[laravel::test]
async fn backup_exercise_restores_into_a_temporary_directory_and_checks_every_repository(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge").await?;
    let (commit_id, _blob) = commit(&repository, "Initial commit")?;
    let backup = backup_directory(&repository);
    let backup_text = backup.to_string_lossy().into_owned();
    app.command(&format!("backup:create {backup_text} --repository {}", repository.id))
        .await
        .assert_successful();

    app.command(&format!("backup:exercise {backup_text}"))
        .await
        .assert_successful()
        .assert_output_contains("ok      #")
        .assert_error_output_contains("Restored ")
        .assert_error_output_contains("checked 1 repositories.");

    // The exercise restores into its own temporary directory; the live repository is untouched.
    let live = engine::open(&storage::root(), owner.id, repository.id)?;
    assert_eq!(engine::resolve_commit(&live, "refs/heads/main")?, Some(commit_id));

    // A tampered backup fails the exercise instead of restoring silently.
    let head = backup.join(format!("users/{}/{}.git/HEAD", owner.id, repository.id));
    std::fs::write(&head, b"tampered")?;
    app.command(&format!("backup:exercise {backup_text}"))
        .await
        .assert_failed()
        .assert_error_output_contains("can't exercise the backup");

    Ok(())
}
