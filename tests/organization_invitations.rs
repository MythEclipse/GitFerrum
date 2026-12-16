use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{AuditLog, Organization, OrganizationInvitation, OrganizationMember, OrganizationRole, User};

async fn organization(owner: &User) -> laravel::Result<Organization> {
    let organization = create!(Organization {
        slug: "acme",
        name: "Acme",
        description: None,
        avatar_url: None,
    })
    .await?;
    create!(OrganizationMember {
        organization: &organization,
        user: owner,
        role: OrganizationRole::Owner,
    })
    .await?;

    Ok(organization)
}

#[laravel::test]
async fn organization_invitations_are_sent_accepted_declined_and_revoked(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let dave = User::factory().create().await?;
    let organization = organization(&alice).await?;
    app.post("/organizations/acme/members")
        .acting_as(&alice)
        .form([("username", dave.username.clone()), ("role", "member".to_owned())])
        .await
        .assert_redirect();

    // Only organization owners invite; guests need a session.
    app.post("/organizations/acme/invitations")
        .json(json!({ "username": bob.username.clone(), "role": "member" }))
        .await
        .assert_unauthorized();
    app.post("/organizations/acme/invitations")
        .acting_as(&bob)
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_forbidden();
    app.post("/organizations/acme/invitations")
        .acting_as(&alice)
        .json(json!({ "username": bob.username.clone(), "role": "member" }))
        .await
        .assert_redirect();

    let invitation = OrganizationInvitation::first_where(OrganizationInvitation::user_id.eq(bob.id))
        .await?
        .expect("the invitation exists");
    assert_eq!(invitation.organization_id, organization.id);
    assert_eq!(invitation.invited_by_id, alice.id);
    assert_eq!(invitation.role, OrganizationRole::Member);
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.invitation_sent"))
            .exists()
            .await?
    );

    // Duplicate invitations, existing members and unknown users are rejected.
    app.post("/organizations/acme/invitations")
        .acting_as(&alice)
        .json(json!({ "username": bob.username.clone(), "role": "member" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/invitations")
        .acting_as(&alice)
        .json(json!({ "username": dave.username.clone(), "role": "member" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/invitations")
        .acting_as(&alice)
        .json(json!({ "username": "ghost-no-account", "role": "member" }))
        .await
        .assert_status(422);

    // Owners see the pending invitation on the organization page; everyone else doesn't.
    app.get("/organizations/acme")
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("invitations", 1)
        .equals("invitations.0.username", bob.username.clone())
        .equals("invitations.0.role", "member")
        .equals("invitations.0.invited_by", alice.username.clone());
    app.get("/organizations/acme")
        .await
        .assert_inertia()
        .has_count("invitations", 0);

    // The invitee sees the invitation on the organizations page.
    app.get("/organizations")
        .acting_as(&bob)
        .await
        .assert_inertia()
        .has_count("invitations", 1)
        .equals("invitations.0.organization_slug", "acme")
        .equals("invitations.0.organization_name", "Acme")
        .equals("invitations.0.invited_by", alice.username.clone());
    app.get("/organizations")
        .acting_as(&carol)
        .await
        .assert_inertia()
        .has_count("invitations", 0);

    // Only the invitee accepts or declines.
    app.post(format!("/invitations/{}/accept", invitation.id))
        .acting_as(&carol)
        .await
        .assert_not_found();
    app.post(format!("/invitations/{}/accept", invitation.id))
        .acting_as(&bob)
        .await
        .assert_redirect();
    let membership = OrganizationMember::query()
        .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(bob.id))
        .first()
        .await?
        .expect("bob joined the organization");
    assert_eq!(membership.role, OrganizationRole::Member);
    assert!(
        OrganizationInvitation::first_where(OrganizationInvitation::id.eq(invitation.id))
            .await?
            .is_none()
    );
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.invitation_accepted"))
            .exists()
            .await?
    );

    // Declining leaves no membership behind.
    app.post("/organizations/acme/invitations")
        .acting_as(&alice)
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_redirect();
    let carol_invite = OrganizationInvitation::first_where(OrganizationInvitation::user_id.eq(carol.id))
        .await?
        .expect("carol was invited");
    app.delete(format!("/invitations/{}", carol_invite.id))
        .acting_as(&bob)
        .await
        .assert_not_found();
    app.delete(format!("/invitations/{}", carol_invite.id))
        .acting_as(&carol)
        .await
        .assert_redirect();
    assert!(
        OrganizationMember::query()
            .filter(OrganizationMember::organization_id.eq(organization.id) & OrganizationMember::user_id.eq(carol.id))
            .first()
            .await?
            .is_none()
    );
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.invitation_declined"))
            .exists()
            .await?
    );

    // Owners revoke pending invitations; plain members can't.
    app.post("/organizations/acme/invitations")
        .acting_as(&alice)
        .json(json!({ "username": carol.username.clone(), "role": "owner" }))
        .await
        .assert_redirect();
    let carol_invite = OrganizationInvitation::first_where(OrganizationInvitation::user_id.eq(carol.id))
        .await?
        .expect("carol was invited again");
    app.delete(format!("/organizations/acme/invitations/{}", carol_invite.id))
        .acting_as(&bob)
        .await
        .assert_forbidden();
    app.delete(format!("/organizations/acme/invitations/{}", carol_invite.id))
        .acting_as(&alice)
        .await
        .assert_redirect();
    assert!(
        OrganizationInvitation::first_where(OrganizationInvitation::id.eq(carol_invite.id))
            .await?
            .is_none()
    );
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("organization.invitation_revoked"))
            .exists()
            .await?
    );

    // An owner invitation grants the owner role once accepted.
    app.post("/organizations/acme/invitations")
        .acting_as(&alice)
        .json(json!({ "username": carol.username.clone(), "role": "owner" }))
        .await
        .assert_redirect();
    let carol_invite = OrganizationInvitation::first_where(OrganizationInvitation::user_id.eq(carol.id))
        .await?
        .expect("carol was invited as owner");
    app.post(format!("/invitations/{}/accept", carol_invite.id))
        .acting_as(&carol)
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
    app.get("/organizations/acme/edit")
        .acting_as(&carol)
        .await
        .assert_inertia();

    Ok(())
}

#[laravel::test]
async fn organization_activity_shows_only_repositories_the_viewer_can_read(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let _organization = organization(&alice).await?;
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "pub", "description": "", "visibility": "public" }))
        .await
        .assert_redirect();
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "priv", "description": "", "visibility": "private" }))
        .await
        .assert_redirect();
    app.post("/acme/pub/issues")
        .acting_as(&alice)
        .form([("title", "Public issue"), ("body", "")])
        .await
        .assert_redirect();
    app.post("/acme/priv/issues")
        .acting_as(&alice)
        .form([("title", "Secret issue"), ("body", "")])
        .await
        .assert_redirect();

    let page = app.get("/organizations/acme").await.assert_inertia();
    let guest_items = page
        .prop("activity")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    assert!(
        guest_items
            .iter()
            .any(|item| item["url"] == "/acme/pub/issues/1" && item["kind"] == "issue"),
        "{guest_items:?}"
    );
    assert!(
        !guest_items
            .iter()
            .any(|item| item["url"].as_str().is_some_and(|url| url.contains("/priv"))),
        "private repository activity leaked: {guest_items:?}"
    );

    let page = app.get("/organizations/acme").acting_as(&alice).await.assert_inertia();
    let alice_items = page
        .prop("activity")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    assert!(
        alice_items.iter().any(|item| item["url"] == "/acme/priv/issues/1"),
        "{alice_items:?}"
    );
    assert!(
        alice_items.iter().any(|item| item["url"] == "/acme/pub/issues/1"),
        "{alice_items:?}"
    );

    Ok(())
}
