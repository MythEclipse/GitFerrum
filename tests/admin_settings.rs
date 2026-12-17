use base64::Engine as _;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::engine;
use app::git::storage::{self, repository_path};
use app::models::{
    AuditLog, Organization, OrganizationMember, OrganizationRole, PersonalAccessToken, Repository, User, Visibility,
    WorkflowJob, WorkflowRun, WorkflowStatus,
};

#[laravel::test]
async fn admin_settings_close_registration_and_switch_maintenance_mode(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    // The pages are admin-only and behind the login wall for guests.
    app.get("/admin/settings").await.assert_redirect_contains("/login");
    app.get("/admin/settings").acting_as(&user).await.assert_forbidden();
    app.patch("/admin/settings")
        .acting_as(&user)
        .json(json!({ "registration_enabled": false, "maintenance_mode": false }))
        .await
        .assert_forbidden();
    app.get("/admin/organizations")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Settings")
        .equals("registration_enabled", true)
        .equals("maintenance_mode", false);

    // Closing registration stops new accounts and is audited.
    app.patch("/admin/settings")
        .acting_as(&admin)
        .json(json!({ "registration_enabled": false, "maintenance_mode": false }))
        .await
        .assert_redirect();
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("settings.updated"))
            .exists()
            .await?
    );
    let before = User::query().count().await?;
    app.post("/register")
        .form([
            ("name", "New Person"),
            ("username", "newperson"),
            ("email", "newperson@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect();
    assert_eq!(User::query().count().await?, before, "registration is closed");
    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("registration_enabled", false);

    // Maintenance mode answers 503 to everything except health, metrics, login and the admin
    // area; an administrator can still reach the settings page to turn it off.
    app.patch("/admin/settings")
        .acting_as(&admin)
        .json(json!({ "registration_enabled": false, "maintenance_mode": true }))
        .await
        .assert_redirect();
    let home = app.get("/").await;
    home.assert_status(503);
    assert!(home.text().contains("down for maintenance"));
    app.get("/explore").await.assert_status(503);
    app.get("/up").await.assert_ok();
    app.get("/metrics").await.assert_ok();
    app.get("/login").await.assert_ok();
    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("maintenance_mode", true);
    app.post("/register")
        .form([
            ("name", "New Person"),
            ("username", "newperson"),
            ("email", "newperson@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_status(503);

    app.patch("/admin/settings")
        .acting_as(&admin)
        .json(json!({ "registration_enabled": true, "maintenance_mode": false }))
        .await
        .assert_redirect();
    app.get("/").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn admins_list_and_delete_organizations_without_repositories(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let owner = User::factory().create().await?;
    let organization = create!(Organization {
        slug: "acme",
        name: "Acme",
        description: None,
        avatar_url: None,
    })
    .await?;
    create!(OrganizationMember {
        organization: &organization,
        user: &owner,
        role: OrganizationRole::Owner,
    })
    .await?;
    let busy = create!(Organization {
        slug: "busy",
        name: "Busy",
        description: None,
        avatar_url: None,
    })
    .await?;
    let mut repository = create!(Repository::factory() {
        owner: &owner,
        name: "site",
        visibility: Visibility::Public,
    })
    .await?;
    let organization_id = busy.id;
    update!(repository {
        organization_id: Some(organization_id)
    })
    .await?;

    app.get("/admin/organizations")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Organizations")
        .has_count("organizations", 2)
        .equals("organizations.0.slug", "acme")
        .equals("organizations.0.members", 1)
        .equals("organizations.0.repositories", 0)
        .equals("organizations.1.slug", "busy")
        .equals("organizations.1.repositories", 1);

    // An organization with repositories is refused.
    app.delete(format!("/admin/organizations/{}", busy.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(Organization::first_where(Organization::id.eq(busy.id)).await?.is_some());
    // An empty organization is deleted and the deletion is audited.
    app.delete(format!("/admin/organizations/{}", organization.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(
        Organization::first_where(Organization::id.eq(organization.id))
            .await?
            .is_none()
    );
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.deleted"))
            .exists()
            .await?
    );
    app.delete("/admin/organizations/999999")
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_list_and_revoke_personal_access_tokens(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let generated = PersonalAccessToken::generate();
    let token = create!(PersonalAccessToken {
        user: &user,
        name: "laptop",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    app.get("/admin/tokens").acting_as(&user).await.assert_forbidden();
    app.delete(format!("/admin/tokens/{}", token.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin/tokens")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Tokens")
        .has_count("tokens", 1)
        .equals("tokens.0.user", user.username.clone())
        .equals("tokens.0.name", "laptop")
        .equals("tokens.0.token_prefix", token.token_prefix.clone());

    app.delete(format!("/admin/tokens/{}", token.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(
        PersonalAccessToken::first_where(PersonalAccessToken::id.eq(token.id))
            .await?
            .is_none()
    );
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("token.revoked"))
            .exists()
            .await?
    );
    app.delete("/admin/tokens/999999")
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_monitor_workflow_jobs(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let owner = User::factory().create().await?;
    let repository = create!(Repository::factory() {
        owner: &owner,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    let run = create!(WorkflowRun {
        repository: &repository,
        workflow_name: "CI",
        workflow_path: ".gitferrum/workflows/ci.json",
        event: "manual",
        reference: "main",
        sha: "1".repeat(40).as_str(),
        status: WorkflowStatus::Queued,
        created_by_id: Some(owner.id),
    })
    .await?;
    for name in ["build", "test"] {
        create!(WorkflowJob {
            workflow_run: &run,
            name: name,
            command: "",
            status: WorkflowStatus::Queued,
            runner_id: None,
            started_at: None,
            completed_at: None,
        })
        .await?;
    }

    app.get("/admin/jobs").acting_as(&owner).await.assert_forbidden();
    app.get("/admin/jobs")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Jobs")
        .equals("queued_jobs", 2)
        .equals("running_jobs", 0)
        .has_count("runs", 1)
        .equals("runs.0.repository", "forge")
        .equals("runs.0.workflow_name", "CI")
        .equals("runs.0.event", "manual")
        .equals("runs.0.reference", "main")
        .equals("runs.0.jobs_total", 2)
        .equals("runs.0.jobs_done", 0);

    Ok(())
}

#[laravel::test]
async fn admins_see_system_health_and_storage_usage(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let owner = User::factory().create().await?;
    let repository = create!(Repository::factory() {
        owner: &owner,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    app::git::engine::init_bare(&app::git::storage::root(), repository.owner_id, repository.id)?;

    app.get("/admin/health").acting_as(&owner).await.assert_forbidden();
    let page = app.get("/admin/health").acting_as(&admin).await.assert_inertia();
    page.component("Admin/Health")
        .equals("repositories", 1)
        .has_count("usage", 6)
        .equals("usage.0.area", "repositories");
    let usage = page
        .prop("usage")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let repositories = usage
        .iter()
        .find(|row| row["area"] == "repositories")
        .expect("repositories row");
    assert!(repositories["files"].as_u64().unwrap_or(0) > 0);
    assert!(repositories["bytes"].as_u64().unwrap_or(0) > 0);

    Ok(())
}

async fn bare_repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

async fn basic_credentials(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "git",
        token_hash: generated.hash,
        token_prefix: generated.prefix,
        last_used_at: None,
        expires_at: None,
    })
    .await?;
    let encoded =
        base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", user.username, generated.plaintext));

    Ok(format!("Basic {encoded}"))
}

#[laravel::test]
async fn admins_set_a_repository_storage_quota_and_pushes_are_refused_past_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let alice = User::factory().create().await?;
    let repository = bare_repository(&alice, "forge").await?;
    let credentials = basic_credentials(&alice).await?;
    let push_url = format!("/{}/forge.git/git-receive-pack", alice.username);

    // Out-of-range quotas are refused with a validation error.
    app.patch("/admin/settings")
        .acting_as(&admin)
        .json(json!({
            "registration_enabled": true,
            "maintenance_mode": false,
            "max_repository_storage_mb": 2_000_000
        }))
        .await
        .assert_status(422);

    // A 1 MiB quota is stored, shown on the settings page and audited.
    app.patch("/admin/settings")
        .acting_as(&admin)
        .json(json!({
            "registration_enabled": true,
            "maintenance_mode": false,
            "max_repository_storage_mb": 1
        }))
        .await
        .assert_redirect();
    assert_eq!(
        app::settings::get_int(app::settings::MAX_REPOSITORY_STORAGE_MB, 0).await?,
        1
    );
    app.get("/admin/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("max_repository_storage_mb", 1);
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("settings.updated"))
            .exists()
            .await?
    );

    // Below the quota the push handler runs; once the repository directory reaches the quota
    // the push is refused with 413.
    let small = app
        .post(&push_url)
        .header("authorization", credentials.clone())
        .body(Vec::<u8>::new())
        .await;
    assert_ne!(small.status().as_u16(), 413);
    let root = storage::root();
    let path = repository_path(&root, repository.owner_id, repository.id);
    std::fs::write(path.join("big.bin"), vec![0u8; 1_100_000]).expect("writes the fixture");
    let refused = app
        .post(&push_url)
        .header("authorization", credentials.clone())
        .body(Vec::<u8>::new())
        .await;
    refused.assert_status(413);
    assert!(refused.text().contains("quota"));

    // Zero turns the quota off again.
    app.patch("/admin/settings")
        .acting_as(&admin)
        .json(json!({
            "registration_enabled": true,
            "maintenance_mode": false,
            "max_repository_storage_mb": 0
        }))
        .await
        .assert_redirect();
    let allowed = app
        .post(&push_url)
        .header("authorization", credentials)
        .body(Vec::<u8>::new())
        .await;
    assert_ne!(allowed.status().as_u16(), 413);

    Ok(())
}
