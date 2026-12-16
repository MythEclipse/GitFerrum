use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{AuditLog, Organization, OrganizationMember, OrganizationRole, Repository, User, Visibility};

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
