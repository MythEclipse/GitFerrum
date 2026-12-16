use base64::Engine;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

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
        name: "docker",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

fn basic(user: &str, token: &str) -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{user}:{token}"))
    )
}

fn digest_of(bytes: &[u8]) -> String {
    format!(
        "sha256:{}",
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    )
}

#[laravel::test]
async fn docker_push_and_pull_through_the_registry_v2_api(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = token_for(&user).await?;
    let repository = bare_repository(&user, "app-image", Visibility::Public).await?;
    let base = format!("/v2/{}/{}", user.username, repository.name);
    let auth = basic(&user.username, &token);

    // API version check.
    let version = app.get("/v2/").await;
    version
        .assert_ok()
        .assert_header("docker-distribution-api-version", "registry/2.0");

    // Upload a layer through the session endpoints.
    let layer: Vec<u8> = b"compressed-layer-bytes".to_vec();
    let digest = digest_of(&layer);
    app.post(format!("{base}/blobs/uploads/")).await.assert_unauthorized();
    let start = app
        .post(format!("{base}/blobs/uploads/"))
        .header("authorization", auth.clone())
        .await;
    start.assert_status(202);
    let upload_location = start.header("location").expect("location header");
    let upload_token = upload_location.rsplit('/').next().expect("upload token").to_owned();
    let patch = app
        .patch(format!("{base}/blobs/uploads/{upload_token}"))
        .header("authorization", auth.clone())
        .body(layer[..7].to_vec())
        .await;
    patch
        .assert_status(202)
        .assert_header("docker-upload-uuid", upload_token.as_str());
    let finish = app
        .put(format!("{base}/blobs/uploads/{upload_token}?digest={digest}"))
        .header("authorization", auth.clone())
        .body(layer[7..].to_vec())
        .await;
    finish
        .assert_status(201)
        .assert_header("docker-content-digest", digest.as_str());
    let blob = app.get(format!("{base}/blobs/{digest}")).await;
    blob.assert_ok()
        .assert_header("content-type", "application/octet-stream");
    assert_eq!(blob.text().into_bytes(), layer);

    // A digest mismatch is refused.
    let bad_start = app
        .post(format!("{base}/blobs/uploads/"))
        .header("authorization", auth.clone())
        .await;
    let bad_token = bad_start
        .header("location")
        .expect("location header")
        .rsplit('/')
        .next()
        .expect("token")
        .to_owned();
    app.put(format!(
        "{base}/blobs/uploads/{bad_token}?digest=sha256:{}",
        "0".repeat(64)
    ))
    .header("authorization", auth.clone())
    .body(b"different".to_vec())
    .await
    .assert_status(400);

    // Push a manifest by tag and read it back by tag and digest.
    let manifest = serde_json::to_vec(&json!({
        "schemaVersion": 2,
        "mediaType": "application/vnd.oci.image.manifest.v1+json",
        "config": { "mediaType": "application/vnd.oci.image.config.v1+json", "digest": digest, "size": layer.len() },
        "layers": [],
    }))?;
    let manifest_digest = digest_of(&manifest);
    let put = app
        .put(format!("{base}/manifests/latest"))
        .header("authorization", auth.clone())
        .header("content-type", "application/vnd.oci.image.manifest.v1+json")
        .body(manifest.clone())
        .await;
    put.assert_status(201)
        .assert_header("docker-content-digest", manifest_digest.as_str());
    app.put(format!("{base}/manifests/latest"))
        .header("authorization", auth.clone())
        .body(b"not json".to_vec())
        .await
        .assert_status(400);
    let by_tag = app.get(format!("{base}/manifests/latest")).await;
    by_tag
        .assert_ok()
        .assert_header("content-type", "application/vnd.oci.image.manifest.v1+json")
        .assert_header("docker-content-digest", manifest_digest.as_str());
    assert_eq!(by_tag.text().into_bytes(), manifest);
    let by_digest = app.get(format!("{base}/manifests/{manifest_digest}")).await;
    by_digest.assert_ok();
    app.get(format!("{base}/tags/list"))
        .await
        .assert_ok()
        .assert_json(json!({
            "name": format!("{}/app-image", user.username),
            "tags": ["latest"],
        }));

    // A private repository requires the token for every endpoint.
    let private = bare_repository(&user, "private-image", Visibility::Private).await?;
    let private_base = format!("/v2/{}/{}", user.username, private.name);
    app.get(format!("{private_base}/tags/list")).await.assert_status(404);
    let denied = app.post(format!("{private_base}/blobs/uploads/")).await;
    denied
        .assert_unauthorized()
        .assert_header_contains("www-authenticate", "Basic");
    app.get(format!("{private_base}/tags/list"))
        .header("authorization", basic(&user.username, &token))
        .await
        .assert_ok();

    Ok(())
}
