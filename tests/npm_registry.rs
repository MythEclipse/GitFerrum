use base64::Engine;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use sha1::Sha1;
use sha2::Digest;

use app::models::{NpmVersion, PersonalAccessToken, Repository, User, Visibility};
use app::packages as store;

fn sha1_hex(bytes: &[u8]) -> String {
    Sha1::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn publish_document(name: &str, version: &str, tarball: &[u8], shasum: Option<String>) -> Value {
    let encoded = base64::engine::general_purpose::STANDARD.encode(tarball);
    let declared = shasum.unwrap_or_else(|| sha1_hex(tarball));
    let metadata = json!({
        "name": name,
        "version": version,
        "description": "a test package",
        "dist": { "shasum": declared },
    });
    json!({
        "_id": name,
        "name": name,
        "dist-tags": { "latest": version },
        "versions": { version: metadata },
        "_attachments": {
            format!("{name}-{version}.tgz"): {
                "content_type": "application/octet-stream",
                "data": encoded,
                "length": tarball.len(),
            }
        },
    })
}

async fn token_for(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "npm",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

#[laravel::test]
async fn a_repository_serves_an_npm_registry(app: Application) -> laravel::Result<()> {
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
    let base = format!("/api/npm/{}/forge", alice.username);
    let tarball = b"npm tarball bytes".to_vec();
    let document = publish_document("hello-npm", "1.0.0", &tarball, None);

    // Publishing needs a write token.
    app.put(format!("{base}/hello-npm"))
        .json(&document)
        .await
        .assert_unauthorized();
    app.put(format!("{base}/hello-npm"))
        .header("authorization", format!("Bearer {bob_token}"))
        .json(&document)
        .await
        .assert_forbidden();
    app.put(format!("{base}/hello-npm"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(&document)
        .await
        .assert_status(201)
        .assert_json(json!({ "ok": true }));
    let row = NpmVersion::query()
        .filter(NpmVersion::name.eq("hello-npm"))
        .first()
        .await?
        .expect("the version was stored");
    assert_eq!(row.version, "1.0.0");
    assert_eq!(row.filename, "hello-npm-1.0.0.tgz");
    assert_eq!(row.shasum, sha1_hex(&tarball));
    assert_eq!(row.sha256, store::digest(&tarball));
    assert!(row.integrity.starts_with("sha512-"));

    // Duplicate versions, mismatched shasums and missing attachments are refused.
    app.put(format!("{base}/hello-npm"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(&document)
        .await
        .assert_status(400)
        .assert_json(json!({ "error": "cannot publish over existing version 1.0.0" }));
    let wrong = publish_document("hello-npm", "2.0.0", &tarball, Some("0".repeat(40)));
    app.put(format!("{base}/hello-npm"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(&wrong)
        .await
        .assert_status(400);
    let mut missing = publish_document("hello-npm", "2.0.0", &tarball, None);
    missing.as_object_mut().expect("object").remove("_attachments");
    app.put(format!("{base}/hello-npm"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(&missing)
        .await
        .assert_status(400);
    app.put(format!("{base}/.bad"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(&document)
        .await
        .assert_status(400);

    // The packument lists every version with its tarball URL, shasum and integrity.
    app.put(format!("{base}/hello-npm"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(&publish_document("hello-npm", "1.1.0", b"second tarball", None))
        .await
        .assert_status(201);
    let packument = app.get(format!("{base}/hello-npm")).await;
    let body = packument.assert_ok().json();
    assert_eq!(body["name"], "hello-npm");
    assert_eq!(body["dist-tags"]["latest"], "1.1.0");
    assert_eq!(body["versions"]["1.0.0"]["description"], "a test package");
    assert_eq!(
        body["versions"]["1.0.0"]["dist"]["tarball"],
        format!("http://localhost{base}/hello-npm/-/hello-npm-1.0.0.tgz")
    );
    assert_eq!(body["versions"]["1.0.0"]["dist"]["shasum"], sha1_hex(&tarball));
    assert_eq!(body["versions"]["1.1.0"]["dist"]["shasum"], sha1_hex(b"second tarball"));
    assert!(
        body["versions"]["1.0.0"]["dist"]["integrity"]
            .as_str()
            .is_some_and(|value| value.starts_with("sha512-"))
    );
    let tarball_url = body["versions"]["1.0.0"]["dist"]["tarball"]
        .as_str()
        .expect("tarball url")
        .to_owned();
    let tarball_path = tarball_url.trim_start_matches("http://localhost");
    assert_eq!(app.get(tarball_path).await.assert_ok().text(), "npm tarball bytes");
    app.get(format!("{base}/hello-npm/-/hello-npm-9.9.9.tgz"))
        .await
        .assert_not_found();
    app.get(format!("{base}/no-such-package")).await.assert_not_found();

    // Private repositories hide the packument and tarballs from anonymous callers.
    let private_base = format!("/api/npm/{}/secret", alice.username);
    app.put(format!("{private_base}/hidden-npm"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(&publish_document("hidden-npm", "1.0.0", &tarball, None))
        .await
        .assert_status(201);
    app.get(format!("{private_base}/hidden-npm")).await.assert_not_found();
    app.get(format!("{private_base}/hidden-npm"))
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok();
    let download = format!("{private_base}/hidden-npm/-/hidden-npm-1.0.0.tgz");
    app.get(&download).await.assert_not_found();
    app.get(&download)
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok();

    Ok(())
}
