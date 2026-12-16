use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{AuditLog, Repository, User, Visibility};

async fn repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

#[laravel::test]
async fn the_admin_area_is_closed_to_non_admins(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let target = User::factory().create().await?;

    app.get("/admin").acting_as(&user).await.assert_forbidden();
    app.get("/admin/users").acting_as(&user).await.assert_forbidden();
    app.get("/admin/repositories").acting_as(&user).await.assert_forbidden();
    app.get("/admin/audit").acting_as(&user).await.assert_forbidden();
    app.post(format!("/admin/users/{}/suspend", target.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.delete(format!("/admin/repositories/{}", target.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin").await.assert_redirect_contains("/login");

    Ok(())
}

#[laravel::test]
async fn admins_see_counts_and_can_suspend_or_promote_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let target = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Index")
        .equals("counts.users", 2)
        .equals("counts.suspended_users", 0);
    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users", 2)
        .equals("self_id", admin.id)
        .equals("users.0.username", target.username.clone())
        .equals("users.0.suspended", false);

    app.post(format!("/admin/users/{}/suspend", target.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let suspended = User::first_where(User::id.eq(target.id))
        .await?
        .expect("the user exists");
    assert!(suspended.is_suspended());
    let audit = AuditLog::first_where(AuditLog::action.eq("user.suspended"))
        .await?
        .expect("the suspension is audited");
    assert_eq!(audit.actor_id, Some(admin.id));

    app.post("/login")
        .from("/login")
        .form([("email", target.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post(format!("/admin/users/{}/suspend", admin.id))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_status(422);

    app.post(format!("/admin/users/{}/unsuspend", target.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(
        !User::first_where(User::id.eq(target.id))
            .await?
            .expect("the user exists")
            .is_suspended()
    );
    assert!(
        AuditLog::first_where(AuditLog::action.eq("user.unsuspended"))
            .await?
            .is_some()
    );

    app.patch(format!("/admin/users/{}/admin", target.id))
        .acting_as(&admin)
        .json(json!({ "admin": true }))
        .await
        .assert_redirect();
    assert!(
        User::first_where(User::id.eq(target.id))
            .await?
            .expect("the user exists")
            .is_admin
    );
    assert!(
        AuditLog::first_where(AuditLog::action.eq("user.promoted"))
            .await?
            .is_some()
    );

    app.patch(format!("/admin/users/{}/admin", admin.id))
        .acting_as(&admin)
        .json(json!({ "admin": false }))
        .await
        .assert_status(422);

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("counts.suspended_users", 0);

    Ok(())
}

#[laravel::test]
async fn admins_can_list_and_delete_repositories(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let owner = User::factory().create().await?;
    let repository = repository(&owner, "forge").await?;
    let path = storage::repository_path(&storage::root(), owner.id, repository.id);

    app.get("/admin/repositories")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Repositories")
        .has_count("repositories", 1)
        .equals("repositories.0.owner", owner.username.clone())
        .equals("repositories.0.name", "forge");

    app.delete(format!("/admin/repositories/{}", repository.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(
        Repository::first_where(Repository::id.eq(repository.id))
            .await?
            .is_none()
    );
    assert!(!path.exists());
    assert!(
        AuditLog::first_where(AuditLog::action.eq("repository.deleted"))
            .await?
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn sensitive_repository_actions_show_up_in_the_audit_log(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let owner = User::factory().create().await?;
    let repository = repository(&owner, "forge").await?;

    app.patch(format!("/{}/forge/rename", owner.username))
        .acting_as(&owner)
        .json(json!({ "name": "ironforge" }))
        .await
        .assert_redirect();
    let record = AuditLog::first_where(AuditLog::action.eq("repository.renamed"))
        .await?
        .expect("the rename is audited");
    assert_eq!(record.actor_id, Some(owner.id));
    assert!(record.summary.contains("ironforge"));

    app.get("/admin/audit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Audit")
        .has_count("audit", 1)
        .equals("audit.0.action", "repository.renamed")
        .equals("audit.0.actor.username", owner.username.clone());
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("audit", 1);

    let _ = repository;

    Ok(())
}
