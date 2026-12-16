use base64::Engine;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, lfs as lfs_store, storage};
use app::models::{CollaboratorRole, LfsObject, Repository, RepositoryCollaborator, User, Visibility};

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

    app.post(&format!("{upload_path}/verify"))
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
    app.post(&format!("{upload_path}/verify"))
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

    app.put(&format!("/{}/forge.git/info/lfs/objects/{oid}", owner.username))
        .header("authorization", basic(&owner))
        .body(content.to_vec())
        .await
        .assert_ok();
    let directory = storage::root().join("lfs").join(repository.id.to_string());
    assert!(directory.is_dir());

    app.delete(&format!("/{}/forge", owner.username))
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
