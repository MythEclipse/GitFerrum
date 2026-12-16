use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{AuditLog, Organization, OrganizationMember, OrganizationRole, User};

#[laravel::test]
async fn organizations_are_created_with_a_slug_and_shown_publicly(app: Application) -> laravel::Result<()> {
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let _taken = create!(User::factory() { username: "taken" }).await?;

    app.post("/organizations")
        .acting_as(&bob)
        .form([
            ("name", "Acme Labs"),
            ("description", "Open source tools"),
            ("avatar_url", "https://example.com/acme.png"),
        ])
        .await
        .assert_redirect();

    let organization = Organization::first_where(Organization::slug.eq("acme-labs"))
        .await?
        .expect("the organization exists");
    assert_eq!(organization.name, "Acme Labs");
    assert_eq!(organization.description.as_deref(), Some("Open source tools"));
    assert_eq!(organization.avatar_url.as_deref(), Some("https://example.com/acme.png"));
    let membership = OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(bob.id))
        .first()
        .await?
        .expect("the creator is a member");
    assert_eq!(membership.role, OrganizationRole::Owner);
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.created"))
            .exists()
            .await?
    );

    // Guests see the public organization page and member list, without management controls.
    let page = app.get("/organizations/acme-labs").await.assert_inertia();
    page.component("Organizations/Show")
        .equals("organization.name", "Acme Labs")
        .equals("organization.slug", "acme-labs")
        .has_count("members", 1)
        .equals("members.0.username", bob.username.clone())
        .equals("members.0.role", "owner")
        .equals("can_manage", false)
        .equals("viewer_username", serde_json::Value::Null);
    app.get("/organizations")
        .await
        .assert_inertia()
        .component("Organizations/Index")
        .has_count("organizations", 1)
        .equals("organizations.0.slug", "acme-labs")
        .equals("signed_in", false);

    // The owner gets management controls and the index flags a signed-in visitor.
    app.get("/organizations/acme-labs")
        .acting_as(&bob)
        .await
        .assert_inertia()
        .equals("can_manage", true)
        .equals("viewer_role", "owner")
        .equals("viewer_username", bob.username.clone());
    app.get("/organizations")
        .acting_as(&bob)
        .await
        .assert_inertia()
        .equals("signed_in", true);

    // The slug is derived from the name, so a second organization with the same name clashes.
    app.post("/organizations")
        .acting_as(&carol)
        .from("/organizations/new")
        .form([("name", "Acme Labs"), ("description", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    // Slugs must not shadow user accounts, and names need letters or digits.
    app.post("/organizations")
        .acting_as(&carol)
        .from("/organizations/new")
        .form([("name", "Taken!"), ("description", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    app.post("/organizations")
        .acting_as(&carol)
        .from("/organizations/new")
        .form([("name", "!!!"), ("description", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);
    assert_eq!(Organization::query().count().await?, 1);

    // Unknown slugs are 404.
    app.get("/organizations/missing").await.assert_not_found();
    // Signing in is required to open the create form.
    app.get("/organizations/new").await.assert_redirect();
    app.get("/organizations/new").acting_as(&bob).await.assert_inertia();

    Ok(())
}

#[laravel::test]
async fn organization_editing_roles_and_membership_are_owner_gated(app: Application) -> laravel::Result<()> {
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let dave = User::factory().create().await?;

    app.post("/organizations")
        .acting_as(&bob)
        .form([("name", "Acme"), ("description", "")])
        .await
        .assert_redirect();

    // Non-members cannot edit or see the edit form.
    app.put("/organizations/acme")
        .acting_as(&carol)
        .json(json!({ "name": "Hijacked", "description": "" }))
        .await
        .assert_forbidden();
    app.get("/organizations/acme/edit")
        .acting_as(&carol)
        .await
        .assert_forbidden();
    app.put("/organizations/acme")
        .acting_as(&bob)
        .json(json!({ "name": "Acme Incorporated", "description": "Now bigger" }))
        .await
        .assert_redirect();
    let organization = Organization::first_where(Organization::slug.eq("acme"))
        .await?
        .expect("the organization exists");
    assert_eq!(organization.name, "Acme Incorporated");
    assert_eq!(organization.description.as_deref(), Some("Now bigger"));
    assert_eq!(organization.slug, "acme");
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.updated"))
            .exists()
            .await?
    );

    // Guests can't add members.
    app.post("/organizations/acme/members")
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_unauthorized();

    // Owners add existing users; duplicates and unknown usernames are rejected.
    app.post("/organizations/acme/members")
        .acting_as(&bob)
        .from("/organizations/acme")
        .form([("username", carol.username.clone()), ("role", "member".to_owned())])
        .await
        .assert_redirect();
    let carol_member = OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(carol.id))
        .first()
        .await?
        .expect("carol is a member");
    assert_eq!(carol_member.role, OrganizationRole::Member);
    app.post("/organizations/acme/members")
        .acting_as(&bob)
        .from("/organizations/acme")
        .form([("username", carol.username.clone()), ("role", "member".to_owned())])
        .await
        .assert_redirect_back_with_errors(&["username"]);
    app.post("/organizations/acme/members")
        .acting_as(&bob)
        .from("/organizations/acme")
        .form([
            ("username", "ghost-person-without-account".to_owned()),
            ("role", "member".to_owned()),
        ])
        .await
        .assert_redirect_back_with_errors(&["username"]);

    // Plain members can't manage other members.
    app.post("/organizations/acme/members")
        .acting_as(&carol)
        .json(json!({ "username": dave.username.clone(), "role": "member" }))
        .await
        .assert_forbidden();
    app.put(format!("/organizations/acme/members/{}", bob.username))
        .acting_as(&carol)
        .json(json!({ "role": "member" }))
        .await
        .assert_forbidden();

    // Promoting carol lets her demote bob; the last owner can't be demoted or removed.
    app.put(format!("/organizations/acme/members/{}", carol.username))
        .acting_as(&bob)
        .json(json!({ "role": "owner" }))
        .await
        .assert_redirect();
    assert_eq!(
        OrganizationMember::query()
            .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(carol.id))
            .first()
            .await?
            .map(|member| member.role),
        Some(OrganizationRole::Owner)
    );
    app.put(format!("/organizations/acme/members/{}", bob.username))
        .acting_as(&carol)
        .json(json!({ "role": "member" }))
        .await
        .assert_redirect();
    app.put(format!("/organizations/acme/members/{}", carol.username))
        .acting_as(&carol)
        .json(json!({ "role": "member" }))
        .await
        .assert_status(422);
    app.delete(format!("/organizations/acme/members/{}", carol.username))
        .acting_as(&carol)
        .json(json!({}))
        .await
        .assert_status(422);

    // A former owner can no longer remove carol, who removes bob instead.
    app.delete(format!("/organizations/acme/members/{}", carol.username))
        .acting_as(&bob)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.delete(format!("/organizations/acme/members/{}", bob.username))
        .acting_as(&carol)
        .json(json!({}))
        .await
        .assert_redirect();
    assert!(
        OrganizationMember::query()
            .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(bob.id))
            .first()
            .await?
            .is_none()
    );

    // A member may leave on their own.
    app.post("/organizations/acme/members")
        .acting_as(&carol)
        .form([("username", dave.username.clone()), ("role", "member".to_owned())])
        .await
        .assert_redirect();
    app.delete(format!("/organizations/acme/members/{}", dave.username))
        .acting_as(&dave)
        .json(json!({}))
        .await
        .assert_redirect();
    app.delete("/organizations/acme/members/never-a-member")
        .acting_as(&dave)
        .json(json!({}))
        .await
        .assert_not_found();

    // Only owners delete the organization, and deleting removes its memberships.
    app.delete("/organizations/acme")
        .acting_as(&dave)
        .await
        .assert_forbidden();
    app.delete("/organizations/acme")
        .acting_as(&carol)
        .await
        .assert_redirect();
    assert!(
        Organization::first_where(Organization::slug.eq("acme"))
            .await?
            .is_none()
    );
    assert_eq!(
        OrganizationMember::query()
            .filter(OrganizationMember::organization_id.eq(organization.id))
            .count()
            .await?,
        0
    );
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.deleted"))
            .exists()
            .await?
    );

    Ok(())
}
