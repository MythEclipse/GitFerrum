use base64::Engine;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, lfs as lfs_store, storage};
use app::models::{CollaboratorRole, LfsObject, LfsQuota, Repository, RepositoryCollaborator, User, Visibility};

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

fn basic(user: &User) -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{}:password", user.username))
    )
}

fn lfs_url(owner: &User, repository: &str, suffix: &str) -> String {
    format!("/{}/{repository}.git/info/lfs/objects{suffix}", owner.username)
}

#[laravel::test]
async fn batch_upload_download_and_verify_round_trip(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let contributor = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &contributor,
        role: CollaboratorRole::Write,
    })
    .await?;

    let content = b"binary-ish payload for lfs\n";
    let oid = lfs_store::oid_of(content);
    let size = content.len() as i64;
    let batch = lfs_url(&owner, "forge", "/batch");

    let response = app
        .post(&batch)
        .header("authorization", basic(&contributor))
        .json(json!({ "operation": "upload", "objects": [{ "oid": oid, "size": size }] }))
        .await;
    let body = response.assert_ok().json();
    assert_eq!(body["transfer"], "basic");
    let upload_href = body["objects"][0]["actions"]["upload"]["href"]
        .as_str()
        .expect("upload action href")
        .to_owned();
    assert!(upload_href.ends_with(&format!("/info/lfs/objects/{oid}")));
    assert!(body["objects"][0]["actions"]["verify"]["href"].is_string());
    assert_eq!(
        body["objects"][0]["actions"]["upload"]["header"]["authorization"],
        basic(&contributor)
    );

    let upload_path = format!("/{}/forge.git/info/lfs/objects/{oid}", owner.username);
    app.put(&upload_path)
        .header("authorization", basic(&contributor))
        .header("content-type", "application/octet-stream")
        .body(content.to_vec())
        .await
        .assert_ok();

    let stored = LfsObject::first_where(LfsObject::repository_id.eq(repository.id))
        .await?
        .expect("the object is recorded");
    assert_eq!(stored.oid, oid);
    assert_eq!(stored.size, size);
    assert!(lfs_store::exists(&storage::root(), repository.id, &oid));

    app.post(format!("{upload_path}/verify"))
        .header("authorization", basic(&contributor))
        .json(json!({ "oid": oid, "size": size }))
        .await
        .assert_ok();

    let again = app
        .post(&batch)
        .header("authorization", basic(&contributor))
        .json(json!({ "operation": "upload", "objects": [{ "oid": oid, "size": size }] }))
        .await;
    assert!(again.assert_ok().json()["objects"][0].get("actions").is_none());

    let download_batch = app
        .post(&batch)
        .json(json!({ "operation": "download", "objects": [{ "oid": oid, "size": size }] }))
        .await;
    assert!(download_batch.assert_ok().json()["objects"][0]["actions"]["download"]["href"].is_string());

    let downloaded = app.get(&upload_path).await;
    assert_eq!(downloaded.assert_ok().text(), "binary-ish payload for lfs\n");

    assert_eq!(
        LfsObject::query()
            .filter(LfsObject::repository_id.eq(repository.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn uploads_must_match_their_oid_and_need_write_access(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = bare_repository(&owner, "secret", Visibility::Private).await?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &reader,
        role: CollaboratorRole::Read,
    })
    .await?;

    let content = b"real bytes";
    let oid = lfs_store::oid_of(content);
    let size = content.len() as i64;
    let batch = lfs_url(&owner, "secret", "/batch");
    let upload_path = format!("/{}/secret.git/info/lfs/objects/{oid}", owner.username);

    app.post(&batch)
        .json(json!({ "operation": "upload", "objects": [{ "oid": oid, "size": size }] }))
        .await
        .assert_unauthorized();
    app.post(&batch)
        .header("authorization", basic(&stranger))
        .json(json!({ "operation": "upload", "objects": [{ "oid": oid, "size": size }] }))
        .await
        .assert_not_found();
    app.post(&batch)
        .header("authorization", basic(&reader))
        .json(json!({ "operation": "upload", "objects": [{ "oid": oid, "size": size }] }))
        .await
        .assert_not_found();
    app.put(&upload_path)
        .header("authorization", basic(&reader))
        .body(content.to_vec())
        .await
        .assert_not_found();
    app.post(&batch)
        .json(json!({ "operation": "download", "objects": [{ "oid": oid, "size": size }] }))
        .await
        .assert_unauthorized();
    app.get(&upload_path).await.assert_unauthorized();
    app.get(&upload_path)
        .header("authorization", basic(&stranger))
        .await
        .assert_not_found();
    app.get(&upload_path)
        .header("authorization", basic(&owner))
        .await
        .assert_not_found();

    let wrong = serde_json::to_vec(b"something else")?;
    app.put(&upload_path)
        .header("authorization", basic(&owner))
        .body(wrong)
        .await
        .assert_status(422);
    assert!(
        LfsObject::first_where(LfsObject::repository_id.eq(repository.id))
            .await?
            .is_none()
    );

    app.put(&upload_path)
        .header("authorization", basic(&owner))
        .body(content.to_vec())
        .await
        .assert_ok();
    app.post(format!("{upload_path}/verify"))
        .header("authorization", basic(&owner))
        .json(json!({ "oid": oid, "size": size + 5 }))
        .await
        .assert_status(422);

    let missing = lfs_store::oid_of(b"never uploaded");
    let missing_batch = lfs_url(&owner, "secret", "/batch");
    let response = app
        .post(&missing_batch)
        .header("authorization", basic(&owner))
        .json(json!({ "operation": "download", "objects": [{ "oid": missing, "size": 13 }] }))
        .await;
    assert_eq!(response.assert_ok().json()["objects"][0]["error"]["code"], 404);

    Ok(())
}

#[laravel::test]
async fn deleting_a_repository_removes_its_lfs_objects(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    let content = b"to be removed";
    let oid = lfs_store::oid_of(content);

    app.put(format!("/{}/forge.git/info/lfs/objects/{oid}", owner.username))
        .header("authorization", basic(&owner))
        .body(content.to_vec())
        .await
        .assert_ok();
    let directory = storage::root().join("lfs").join(repository.id.to_string());
    assert!(directory.is_dir());

    app.delete(format!("/{}/forge", owner.username))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert!(!directory.exists());
    assert!(
        LfsObject::first_where(LfsObject::repository_id.eq(repository.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn lfs_quota_limits_batch_and_upload(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    let quota_url = format!("/{}/forge/lfs-quota", owner.username);

    app.patch(&quota_url)
        .acting_as(&other)
        .json(json!({ "quota_mb": 1 }))
        .await
        .assert_not_found();
    app.patch(&quota_url)
        .acting_as(&owner)
        .json(json!({ "quota_mb": -5 }))
        .await
        .assert_status(422);
    app.patch(&quota_url)
        .acting_as(&owner)
        .json(json!({ "quota_mb": 1 }))
        .await
        .assert_redirect();
    let quota = LfsQuota::first_where(LfsQuota::repository_id.eq(repository.id))
        .await?
        .expect("the quota is recorded");
    assert_eq!(quota.quota_bytes, 1_048_576);

    let settings_page = format!("/{}/forge/settings", owner.username);
    app.get(&settings_page)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("lfs_quota_bytes", 1_048_576)
        .equals("lfs_usage_bytes", 0);

    let small = b"small payload";
    let small_oid = lfs_store::oid_of(small);
    app.put(&format!("/{}/forge.git/info/lfs/objects/{small_oid}", owner.username))
        .header("authorization", basic(&owner))
        .body(small.to_vec())
        .await
        .assert_ok();
    app.get(&settings_page)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("lfs_usage_bytes", 13);

    let big = vec![7u8; 2 * 1024 * 1024];
    let big_oid = lfs_store::oid_of(&big);
    let batch = app
        .post(&format!("/{}/forge.git/info/lfs/objects/batch", owner.username))
        .header("authorization", basic(&owner))
        .json(json!({ "operation": "upload", "objects": [{ "oid": big_oid, "size": big.len() }] }))
        .await;
    let body = batch.assert_ok().json();
    assert_eq!(body["objects"][0]["error"]["code"], 422);
    assert!(
        body["objects"][0]["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("quota")
    );
    assert!(body["objects"][0].get("actions").is_none());

    app.put(&format!("/{}/forge.git/info/lfs/objects/{big_oid}", owner.username))
        .header("authorization", basic(&owner))
        .body(big.clone())
        .await
        .assert_status(422);
    assert!(!lfs_store::exists(&storage::root(), repository.id, &big_oid));
    assert!(
        LfsObject::first_where(LfsObject::repository_id.eq(repository.id) & LfsObject::oid.eq(&big_oid))
            .await?
            .is_none()
    );

    app.patch(&quota_url)
        .acting_as(&owner)
        .json(json!({ "quota_mb": null }))
        .await
        .assert_redirect();
    assert!(
        LfsQuota::first_where(LfsQuota::repository_id.eq(repository.id))
            .await?
            .is_none()
    );
    app.put(&format!("/{}/forge.git/info/lfs/objects/{big_oid}", owner.username))
        .header("authorization", basic(&owner))
        .body(big)
        .await
        .assert_ok();

    Ok(())
}

fn pointer_text(oid: &str, size: usize) -> Vec<u8> {
    format!("version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize {size}\n").into_bytes()
}

/// Writes a root commit on `refs/heads/main` whose `asset.bin` holds `content`.
fn commit_pointer(repository: &Repository, content: &[u8]) -> laravel::Result<()> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = repo.write_blob(content)?.detach();
    let tree = repo
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: gix::bstr::BString::from("asset.bin"),
                oid: blob,
            }],
        })?
        .detach();
    let signature = gix::actor::Signature {
        name: "Ada Lovelace".into(),
        email: "ada@example.com".into(),
        time: gix::date::Time {
            seconds: 1_700_000_000,
            offset: 0,
        },
    };
    let commit = repo
        .write_object(&gix::objs::Commit {
            tree,
            parents: Default::default(),
            author: signature.clone(),
            committer: signature,
            encoding: None,
            message: "Add an LFS pointer\n".into(),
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

    Ok(())
}

#[laravel::test]
async fn prune_removes_unreferenced_lfs_objects(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    let root = storage::root();
    let kept_bytes = b"referenced by the pointer\n";
    let kept_oid = lfs_store::oid_of(kept_bytes);
    let orphan_bytes = b"nobody points here\n";
    let orphan_oid = lfs_store::oid_of(orphan_bytes);
    for (bytes, oid) in [
        (kept_bytes.as_slice(), &kept_oid),
        (orphan_bytes.as_slice(), &orphan_oid),
    ] {
        lfs_store::store(&root, repository.id, oid, bytes)?;
        create!(LfsObject {
            repository: &repository,
            oid: oid.as_str(),
            size: bytes.len() as i64,
        })
        .await?;
    }
    commit_pointer(&repository, &pointer_text(&kept_oid, kept_bytes.len()))?;

    let dry_run = format!("lfs:prune --repository {} --dry-run", repository.id);
    app.command(&dry_run)
        .await
        .assert_successful()
        .assert_output_contains("would remove")
        .assert_output_contains(orphan_oid.as_str());
    assert!(
        LfsObject::first_where(LfsObject::repository_id.eq(repository.id) & LfsObject::oid.eq(&orphan_oid))
            .await?
            .is_some()
    );

    let prune = format!("lfs:prune --repository {}", repository.id);
    app.command(&prune)
        .await
        .assert_successful()
        .assert_error_output_contains("removed 1 unreferenced object(s)");
    assert!(
        LfsObject::first_where(LfsObject::repository_id.eq(repository.id) & LfsObject::oid.eq(&orphan_oid))
            .await?
            .is_none()
    );
    assert!(!lfs_store::exists(&root, repository.id, &orphan_oid));
    assert!(lfs_store::exists(&root, repository.id, &kept_oid));
    assert!(
        LfsObject::first_where(LfsObject::repository_id.eq(repository.id) & LfsObject::oid.eq(&kept_oid))
            .await?
            .is_some()
    );

    app.command(&prune)
        .await
        .assert_successful()
        .assert_error_output_contains("no unreferenced LFS objects");

    Ok(())
}
