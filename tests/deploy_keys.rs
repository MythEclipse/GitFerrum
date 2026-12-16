use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{Repository, RepositoryDeployKey, User, Visibility};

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

const KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl ops@example.com";

#[laravel::test]
async fn repository_admins_manage_deploy_keys(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Private).await?;
    let outsider = User::factory().create().await?;

    // Outsiders cannot reach the deploy key endpoint: the private repository answers 404.
    app.post(&format!("/{}/forge/deploy-keys", owner.username))
        .acting_as(&outsider)
        .form([("title", "CI".to_owned()), ("public_key", KEY.to_owned())])
        .await
        .assert_status(404);

    app.post(&format!("/{}/forge/deploy-keys", owner.username))
        .acting_as(&owner)
        .form([
            ("title", "CI".to_owned()),
            ("public_key", KEY.to_owned()),
            ("can_write", "1".to_owned()),
        ])
        .await
        .assert_redirect();
    let key = RepositoryDeployKey::first_where(RepositoryDeployKey::repository_id.eq(repository.id))
        .await?
        .expect("deploy key stored");
    assert_eq!(key.title, "CI");
    assert!(key.can_write);
    assert!(key.fingerprint.starts_with("SHA256:"));
    assert_eq!(key.created_by_id, Some(owner.id));

    // The settings page lists it.
    app.get(&format!("/{}/forge/settings", owner.username))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("deploy_keys.0.title", "CI")
        .equals("deploy_keys.0.can_write", true);

    // A private key is refused.
    app.post(&format!("/{}/forge/deploy-keys", owner.username))
        .from(&format!("/{}/forge/settings", owner.username))
        .acting_as(&owner)
        .form([
            ("title", "bad".to_owned()),
            ("public_key", "-----BEGIN OPENSSH PRIVATE KEY-----\nabc".to_owned()),
        ])
        .await
        .assert_redirect_back_with_errors(&["public_key"]);

    // The same key cannot be registered twice.
    app.post(&format!("/{}/forge/deploy-keys", owner.username))
        .from(&format!("/{}/forge/settings", owner.username))
        .acting_as(&owner)
        .form([("title", "again".to_owned()), ("public_key", KEY.to_owned())])
        .await
        .assert_redirect_back_with_errors(&["public_key"]);

    // Writers can delete a key; unknown ids answer 404.
    app.delete(&format!("/{}/forge/deploy-keys/{}", owner.username, key.id + 500))
        .acting_as(&owner)
        .await
        .assert_status(404);
    app.delete(&format!("/{}/forge/deploy-keys/{}", owner.username, key.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_eq!(
        RepositoryDeployKey::query()
            .filter(RepositoryDeployKey::repository_id.eq(repository.id))
            .count()
            .await?,
        0
    );

    Ok(())
}
