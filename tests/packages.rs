use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{PersonalAccessToken, Repository, User, Visibility};
use app::packages as store;

async fn token_for(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "packages",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

#[laravel::test]
async fn generic_packages_can_be_uploaded_listed_downloaded_and_deleted(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let _public = create!(Repository::factory() {
        owner: &alice,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    let _private = create!(Repository::factory() {
        owner: &alice,
        name: "secret",
        visibility: Visibility::Private,
    })
    .await?;
    let alice_token = token_for(&alice).await?;
    let bob_token = token_for(&bob).await?;
    let url = format!("/api/repositories/{}/forge/packages/tool/1.0.0", alice.username);
    let content = b"hello package".to_vec();

    // Uploading needs a Bearer token with write access.
    app.put(&url).body(content.clone()).await.assert_unauthorized();
    app.put(&url)
        .header("authorization", "Bearer gfr_not-a-real-token")
        .body(content.clone())
        .await
        .assert_unauthorized();
    app.put(&url)
        .header("authorization", format!("Bearer {bob_token}"))
        .body(content.clone())
        .await
        .assert_forbidden();

    let digest = store::digest(&content);
    app.put(format!("{url}?filename=tool-1.0.0.tar.gz"))
        .header("authorization", format!("Bearer {alice_token}"))
        .body(content.clone())
        .await
        .assert_ok()
        .assert_json(json!({
            "name": "tool",
            "version": "1.0.0",
            "filename": "tool-1.0.0.tar.gz",
            "size_bytes": 13,
            "sha256": digest.clone(),
        }));

    // Names, filenames and empty uploads are validated.
    app.put(format!(
        "/api/repositories/{}/forge/packages/.hidden/1.0.0",
        alice.username
    ))
    .header("authorization", format!("Bearer {alice_token}"))
    .body(content.clone())
    .await
    .assert_status(422);
    app.put(format!("{url}?filename=bad/name.bin"))
        .header("authorization", format!("Bearer {alice_token}"))
        .body(content.clone())
        .await
        .assert_status(422);
    app.put(&url)
        .header("authorization", format!("Bearer {alice_token}"))
        .body(Vec::new())
        .await
        .assert_status(422);

    // Any reader lists and downloads; the original filename and bytes come back.
    let list = format!("/api/repositories/{}/forge/packages", alice.username);
    app.get(&list)
        .await
        .assert_ok()
        .assert_json(json!({ "packages": [{ "name": "tool", "versions": [
            { "version": "1.0.0", "filename": "tool-1.0.0.tar.gz", "size_bytes": 13, "sha256": digest }
        ] }] }));
    app.get(&url)
        .await
        .assert_ok()
        .assert_header("content-disposition", "attachment; filename=\"tool-1.0.0.tar.gz\"");
    assert_eq!(app.get(&url).await.text(), "hello package");

    // Re-uploading the same version replaces it instead of adding a second entry.
    let replacement = b"replacement payload".to_vec();
    app.put(format!("{url}?filename=tool-new.bin"))
        .header("authorization", format!("Bearer {alice_token}"))
        .body(replacement.clone())
        .await
        .assert_ok();
    assert_eq!(app.get(&url).await.text(), "replacement payload");
    app.get(&list)
        .await
        .assert_ok()
        .assert_json(json!({ "packages": [{ "name": "tool", "versions": [
            { "version": "1.0.0", "filename": "tool-new.bin", "size_bytes": 19, "sha256": store::digest(&replacement) }
        ] }] }));
    app.put(format!(
        "/api/repositories/{}/forge/packages/tool/2.0.0",
        alice.username
    ))
    .header("authorization", format!("Bearer {alice_token}"))
    .body(b"second".to_vec())
    .await
    .assert_ok();
    app.get(&list)
        .await
        .assert_ok()
        .assert_json(json!({ "packages": [{ "name": "tool", "versions": [
            { "version": "1.0.0" }, { "version": "2.0.0", "filename": "tool-2.0.0.bin" }
        ] }] }));

    // Private repositories hide packages from anonymous callers.
    let private_url = format!("/api/repositories/{}/secret/packages/hidden/1.0.0", alice.username);
    app.put(&private_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .body(b"secret".to_vec())
        .await
        .assert_ok();
    app.get(&private_url).await.assert_not_found();
    app.get(&private_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok();
    app.get(format!("/api/repositories/{}/secret/packages", alice.username))
        .await
        .assert_not_found();

    // Deleting needs write access.
    app.delete(&url)
        .header("authorization", format!("Bearer {bob_token}"))
        .await
        .assert_forbidden();
    app.delete(&url)
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok()
        .assert_json(json!({ "deleted": true, "name": "tool", "version": "1.0.0" }));
    app.get(&url).await.assert_not_found();
    app.get(&list)
        .await
        .assert_ok()
        .assert_json(json!({ "packages": [{ "name": "tool", "versions": [{ "version": "2.0.0" }] }] }));

    // Archived repositories reject uploads.
    let archived = create!(Repository::factory() {
        owner: &alice,
        name: "old",
        visibility: Visibility::Public,
    })
    .await?;
    let mut archived = archived;
    laravel::model::update!(archived {
        archived_at: Some(laravel::now())
    })
    .await?;
    app.put(format!("/api/repositories/{}/old/packages/tool/1.0.0", alice.username))
        .header("authorization", format!("Bearer {alice_token}"))
        .body(content)
        .await
        .assert_forbidden();

    // The web page lists the packages of a readable repository.
    app.get(format!("/{}/forge/packages", alice.username))
        .acting_as(&bob)
        .await
        .assert_inertia()
        .component("Repositories/Packages")
        .has_count("packages", 1)
        .equals("packages.0.name", "tool");

    Ok(())
}
