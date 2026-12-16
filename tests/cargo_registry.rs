use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use app::models::{CrateVersion, PersonalAccessToken, Repository, User, Visibility};
use app::packages as store;

fn publish_body(metadata: &Value, crate_bytes: &[u8]) -> Vec<u8> {
    let metadata = serde_json::to_vec(metadata).expect("metadata encodes");
    let mut body = Vec::new();
    body.extend_from_slice(&(metadata.len() as u32).to_le_bytes());
    body.extend_from_slice(&metadata);
    body.extend_from_slice(&(crate_bytes.len() as u32).to_le_bytes());
    body.extend_from_slice(crate_bytes);

    body
}

fn metadata(name: &str, version: &str) -> Value {
    json!({
        "name": name,
        "vers": version,
        "deps": [],
        "features": { "default": [] },
        "authors": [],
        "description": "a test crate",
        "documentation": null,
        "homepage": null,
        "readme": null,
        "keywords": [],
        "categories": [],
        "license": "MIT",
        "repository": null,
        "badges": {},
        "links": null,
    })
}

async fn token_for(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "cargo",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

#[laravel::test]
async fn a_repository_serves_a_sparse_cargo_registry(app: Application) -> laravel::Result<()> {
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
    let base = format!("/api/crates/{}/forge", alice.username);

    // config.json points cargo at the download base and marks public registries open.
    let config = app.get(format!("{base}/index/config.json")).await;
    config.assert_ok().assert_json(json!({
        "dl": format!("http://localhost{base}/crates"),
        "api": format!("http://localhost{base}/"),
        "auth-required": false,
    }));

    let crate_bytes = b"crate archive bytes".to_vec();
    let checksum = store::digest(&crate_bytes);
    let publish_url = format!("{base}/api/v1/crates/new");

    // Publishing needs a token with write access.
    app.put(&publish_url)
        .body(publish_body(&metadata("hello-crate", "0.1.0"), &crate_bytes))
        .await
        .assert_unauthorized();
    app.put(&publish_url)
        .header("authorization", bob_token.clone())
        .body(publish_body(&metadata("hello-crate", "0.1.0"), &crate_bytes))
        .await
        .assert_forbidden();
    // Cargo sends the raw token in the Authorization header.
    app.put(&publish_url)
        .header("authorization", alice_token.clone())
        .body(publish_body(&metadata("hello-crate", "0.1.0"), &crate_bytes))
        .await
        .assert_ok()
        .assert_json(json!({ "warnings": { "invalid_categories": [], "invalid_badges": [], "other": [] } }));
    let row = CrateVersion::query()
        .filter(CrateVersion::name.eq("hello-crate"))
        .first()
        .await?
        .expect("the crate version was stored");
    assert_eq!(row.version, "0.1.0");
    assert_eq!(row.checksum, checksum);
    assert_eq!(row.size_bytes, 19);

    // Duplicates and malformed bodies are refused.
    app.put(&publish_url)
        .header("authorization", alice_token.clone())
        .body(publish_body(&metadata("hello-crate", "0.1.0"), &crate_bytes))
        .await
        .assert_status(400)
        .assert_json(json!({ "errors": [{ "detail": "crate version `hello-crate@0.1.0` already exists" }] }));
    app.put(&publish_url)
        .header("authorization", alice_token.clone())
        .body(b"not a publish body".to_vec())
        .await
        .assert_status(400);
    let mut bad_name = metadata("hello-crate", "0.2.0");
    bad_name["name"] = json!("Bad Name!");
    app.put(&publish_url)
        .header("authorization", alice_token.clone())
        .body(publish_body(&bad_name, &crate_bytes))
        .await
        .assert_status(400);
    app.put(&publish_url)
        .header("authorization", alice_token.clone())
        .body(publish_body(&metadata("hello-crate", "0.2.0"), b"second release"))
        .await
        .assert_ok();

    // The sparse index serves one JSON line per version at the path cargo derives from the name.
    let index = app.get(format!("{base}/index/he/ll/hello-crate")).await;
    let text = index.assert_ok().text();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).expect("json line"))
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["name"], "hello-crate");
    assert_eq!(lines[0]["vers"], "0.1.0");
    assert_eq!(lines[0]["cksum"], checksum);
    assert_eq!(lines[0]["deps"], json!([]));
    assert_eq!(lines[0]["features"], json!({ "default": [] }));
    assert_eq!(lines[0]["yanked"], false);
    assert_eq!(lines[1]["vers"], "0.2.0");
    app.get(format!("{base}/index/xx/yy/hello-crate"))
        .await
        .assert_not_found();
    app.get(format!("{base}/index/he/ll/no-such-crate"))
        .await
        .assert_not_found();

    // Downloads return the stored bytes.
    let download = format!("{base}/crates/hello-crate/0.1.0/download");
    assert_eq!(app.get(&download).await.assert_ok().text(), "crate archive bytes");
    app.get(format!("{base}/crates/hello-crate/9.9.9/download"))
        .await
        .assert_not_found();

    // Private registries advertise auth-required and hide index files and downloads.
    let private_base = format!("/api/crates/{}/secret", alice.username);
    app.put(format!("{private_base}/api/v1/crates/new"))
        .header("authorization", format!("Bearer {alice_token}"))
        .body(publish_body(&metadata("hidden-crate", "1.0.0"), &crate_bytes))
        .await
        .assert_ok();
    app.get(format!("{private_base}/index/config.json"))
        .await
        .assert_ok()
        .assert_json(json!({ "auth-required": true }));
    app.get(format!("{private_base}/index/hi/dd/hidden-crate"))
        .await
        .assert_not_found();
    app.get(format!("{private_base}/index/hi/dd/hidden-crate"))
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok();
    app.get(format!("{private_base}/crates/hidden-crate/1.0.0/download"))
        .await
        .assert_not_found();
    app.get(format!("{private_base}/crates/hidden-crate/1.0.0/download"))
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok();

    Ok(())
}
