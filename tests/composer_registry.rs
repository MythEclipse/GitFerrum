use base64::Engine;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{PersonalAccessToken, Repository, User, Visibility};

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

async fn token_for(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "composer",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

#[laravel::test]
async fn composer_publish_metadata_and_download(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_for(&user).await?;
    let repository = bare_repository(&user, "php-lib", Visibility::Public).await?;
    let zip: Vec<u8> = b"PK\x03\x04fake-zip-bytes".to_vec();
    let shasum: String = {
        use sha1::{Digest, Sha1};
        Sha1::digest(&zip).iter().map(|byte| format!("{byte:02x}")).collect()
    };
    let base = format!("/api/composer/{}/{}", user.username, repository.name);

    // Publishing needs a token.
    let document = json!({
        "version": "1.0.0",
        "dist": base64::engine::general_purpose::STANDARD.encode(&zip),
        "description": "A widget",
        "type": "library",
        "require": { "php": ">=8.1" },
    });
    app.put(format!("{base}/acme/widget"))
        .json(document.clone())
        .await
        .assert_unauthorized();

    // A declared shasum that does not match is refused.
    let mut wrong = document.clone();
    wrong["shasum"] = json!("0000000000000000000000000000000000000000");
    app.put(format!("{base}/acme/widget"))
        .header("authorization", format!("Bearer {token}"))
        .json(wrong)
        .await
        .assert_status(400);

    app.put(format!("{base}/acme/widget"))
        .header("authorization", format!("Bearer {token}"))
        .json(document.clone())
        .await
        .assert_status(201)
        .assert_json(json!({ "ok": true }));

    // Publishing the same version again is refused; a bad name too.
    app.put(format!("{base}/acme/widget"))
        .header("authorization", format!("Bearer {token}"))
        .json(document.clone())
        .await
        .assert_status(400);
    app.put(format!("{base}/Acme/Widget"))
        .header("authorization", format!("Bearer {token}"))
        .json(document.clone())
        .await
        .assert_status(400);

    // The repository root points Composer at the p2 metadata endpoint.
    let root = app.get(format!("{base}/packages.json")).await;
    root.assert_ok()
        .assert_json_path("metadata-url", json!(format!("http://localhost{base}/p2/%package%")));
    assert!(
        root.json()["available-packages"]
            .as_array()
            .is_some_and(|items| items.iter().any(|item| item == "acme/widget"))
    );

    // The p2 metadata lists the version with its dist URL and shasum.
    let metadata = app.get(format!("{base}/p2/acme/widget")).await;
    metadata
        .assert_ok()
        .assert_json_path("packages.acme/widget.0.version", json!("1.0.0"))
        .assert_json_path("packages.acme/widget.0.description", json!("A widget"))
        .assert_json_path("packages.acme/widget.0.type", json!("library"))
        .assert_json_path("packages.acme/widget.0.require.php", json!(">=8.1"))
        .assert_json_path("packages.acme/widget.0.dist.shasum", json!(shasum))
        .assert_json_path(
            "packages.acme/widget.0.dist.url",
            json!(format!("http://localhost{base}/dists/acme/widget/1.0.0")),
        );

    // The dist URL serves the exact zip bytes.
    let download = app.get(format!("{base}/dists/acme/widget/1.0.0")).await;
    download.assert_ok().assert_header("content-type", "application/zip");
    assert_eq!(download.text().into_bytes(), zip);
    app.get(format!("{base}/p2/acme/missing")).await.assert_status(404);

    // A private repository hides everything from anonymous callers but serves a read token.
    let private = bare_repository(&user, "php-private", Visibility::Private).await?;
    let private_base = format!("/api/composer/{}/{}", user.username, private.name);
    app.put(format!("{private_base}/acme/secret"))
        .header("authorization", format!("Bearer {token}"))
        .json(document)
        .await
        .assert_status(201);
    app.get(format!("{private_base}/packages.json"))
        .await
        .assert_status(404);
    app.get(format!("{private_base}/packages.json"))
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok();

    Ok(())
}
