use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{
    AuditLog, CollaboratorRole, Organization, OrganizationMember, OrganizationRole, Repository, Team, TeamMember,
    TeamRepository, TeamRole, User, Visibility,
};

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

async fn add_org_member(app: &Application, owner: &User, username: &str) -> laravel::Result<()> {
    app.post("/organizations/acme/members")
        .acting_as(owner)
        .form([("username", username.to_owned()), ("role", "member".to_owned())])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn teams_are_created_by_owners_and_managed_by_owners_and_maintainers(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let dave = User::factory().create().await?;
    let _organization = organization(&alice).await?;
    add_org_member(&app, &alice, &bob.username).await?;
    add_org_member(&app, &alice, &carol.username).await?;

    // Only organization owners create teams.
    app.post("/organizations/acme/teams")
        .acting_as(&bob)
        .json(json!({ "name": "Core Team", "description": "" }))
        .await
        .assert_forbidden();
    app.post("/organizations/acme/teams")
        .json(json!({ "name": "Core Team", "description": "" }))
        .await
        .assert_unauthorized();
    app.post("/organizations/acme/teams")
        .acting_as(&alice)
        .json(json!({ "name": "Core Team", "description": "The core folks" }))
        .await
        .assert_redirect();

    let team = Team::first_where(Team::slug.eq("core-team"))
        .await?
        .expect("the team exists");
    assert_eq!(team.name, "Core Team");
    assert_eq!(team.description.as_deref(), Some("The core folks"));
    let creator = TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id) & TeamMember::user_id.eq(alice.id))
        .first()
        .await?
        .expect("the creator joined the team");
    assert_eq!(creator.role, TeamRole::Maintainer);
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("team.created"))
            .exists()
            .await?
    );

    // Duplicate names and unusable names are rejected.
    app.post("/organizations/acme/teams")
        .acting_as(&alice)
        .json(json!({ "name": "Core Team!", "description": "" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/teams")
        .acting_as(&alice)
        .json(json!({ "name": "!!!", "description": "" }))
        .await
        .assert_status(422);

    // The team list is public; management is owner-only.
    app.get("/organizations/acme/teams")
        .await
        .assert_inertia()
        .component("Organizations/Teams")
        .has_count("teams", 1)
        .equals("teams.0.slug", "core-team")
        .equals("teams.0.member_count", 1)
        .equals("can_manage", false);
    app.get("/organizations/acme/teams")
        .acting_as(&alice)
        .await
        .assert_inertia()
        .equals("can_manage", true);

    let page = app.get("/organizations/acme/teams/core-team").await.assert_inertia();
    page.component("Organizations/TeamShow")
        .equals("team.name", "Core Team")
        .has_count("members", 1)
        .equals("members.0.username", alice.username.clone())
        .equals("members.0.role", "maintainer")
        .equals("can_manage", false)
        .equals("is_owner", false);
    app.get("/organizations/acme/teams/core-team")
        .acting_as(&alice)
        .await
        .assert_inertia()
        .equals("can_manage", true)
        .equals("is_owner", true)
        .equals("viewer_username", alice.username.clone());

    // Maintainers (and owners) edit the team; outsiders get 403.
    app.put("/organizations/acme/teams/core-team")
        .acting_as(&dave)
        .json(json!({ "name": "Hijack", "description": "" }))
        .await
        .assert_forbidden();
    app.put("/organizations/acme/teams/core-team")
        .acting_as(&alice)
        .json(json!({ "name": "Core Engineering", "description": "Still core" }))
        .await
        .assert_redirect();
    let team = Team::first_where(Team::id.eq(team.id)).await?.expect("the team exists");
    assert_eq!(team.name, "Core Engineering");
    assert_eq!(team.slug, "core-team");

    // Adding team members requires an organization member; duplicates are rejected.
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&bob)
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_forbidden();
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&alice)
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_redirect();
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&alice)
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&alice)
        .json(json!({ "username": "ghost-no-account", "role": "member" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&alice)
        .json(json!({ "username": dave.username.clone(), "role": "member" }))
        .await
        .assert_status(422);

    // Bob joins the team and is then promoted to maintainer.
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&alice)
        .json(json!({ "username": bob.username.clone(), "role": "member" }))
        .await
        .assert_redirect();
    app.put(format!("/organizations/acme/teams/core-team/members/{}", bob.username))
        .acting_as(&alice)
        .json(json!({ "role": "maintainer" }))
        .await
        .assert_redirect();
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&bob)
        .json(json!({ "username": dave.username.clone(), "role": "member" }))
        .await
        .assert_status(422);
    app.put("/organizations/acme/teams/core-team")
        .acting_as(&bob)
        .json(json!({ "name": "Core", "description": "" }))
        .await
        .assert_redirect();
    app.put(format!(
        "/organizations/acme/teams/core-team/members/{}",
        carol.username
    ))
    .acting_as(&bob)
    .json(json!({ "role": "maintainer" }))
    .await
    .assert_redirect();
    let carol_member = TeamMember::query()
        .filter(TeamMember::team_id.eq(team.id) & TeamMember::user_id.eq(carol.id))
        .first()
        .await?
        .expect("carol is on the team");
    assert_eq!(carol_member.role, TeamRole::Maintainer);

    // Outsiders can't remove members; maintainers can; members may leave on their own.
    app.delete(format!(
        "/organizations/acme/teams/core-team/members/{}",
        carol.username
    ))
    .acting_as(&dave)
    .json(json!({}))
    .await
    .assert_forbidden();
    app.delete(format!(
        "/organizations/acme/teams/core-team/members/{}",
        carol.username
    ))
    .acting_as(&bob)
    .json(json!({}))
    .await
    .assert_redirect();
    app.post("/organizations/acme/teams/core-team/members")
        .acting_as(&bob)
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_redirect();
    app.delete(format!(
        "/organizations/acme/teams/core-team/members/{}",
        carol.username
    ))
    .acting_as(&carol)
    .json(json!({}))
    .await
    .assert_redirect();
    assert!(
        TeamMember::query()
            .filter(TeamMember::team_id.eq(team.id) & TeamMember::user_id.eq(carol.id))
            .first()
            .await?
            .is_none()
    );

    // Only organization owners delete teams; deletion removes memberships.
    app.delete("/organizations/acme/teams/core-team")
        .acting_as(&bob)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.delete("/organizations/acme/teams/core-team")
        .acting_as(&alice)
        .json(json!({}))
        .await
        .assert_redirect();
    assert!(Team::first_where(Team::id.eq(team.id)).await?.is_none());
    assert_eq!(
        TeamMember::query()
            .filter(TeamMember::team_id.eq(team.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn team_repository_grants_give_members_access_and_revocation_takes_it_away(
    app: Application,
) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let dave = User::factory().create().await?;
    let organization = organization(&alice).await?;
    add_org_member(&app, &alice, &bob.username).await?;
    add_org_member(&app, &alice, &carol.username).await?;
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "secret", "description": "", "visibility": "private" }))
        .await
        .assert_redirect();
    app.post("/repositories")
        .acting_as(&alice)
        .form([("name", "personal"), ("description", ""), ("visibility", "private")])
        .await
        .assert_redirect();
    app.post("/organizations/acme/teams")
        .acting_as(&alice)
        .json(json!({ "name": "Devs", "description": "" }))
        .await
        .assert_redirect();
    app.post("/organizations/acme/teams/devs/members")
        .acting_as(&alice)
        .json(json!({ "username": bob.username.clone(), "role": "member" }))
        .await
        .assert_redirect();

    // Without a grant even organization members can't read the private repository.
    app.get("/acme/secret").acting_as(&bob).await.assert_not_found();

    // Only organization owners grant team repository access.
    app.post("/organizations/acme/teams/devs/repositories")
        .acting_as(&bob)
        .json(json!({ "repository": "secret", "role": "write" }))
        .await
        .assert_forbidden();
    app.post("/organizations/acme/teams/devs/repositories")
        .acting_as(&alice)
        .json(json!({ "repository": "missing", "role": "write" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/teams/devs/repositories")
        .acting_as(&alice)
        .json(json!({ "repository": "personal", "role": "write" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/teams/devs/repositories")
        .acting_as(&alice)
        .json(json!({ "repository": "secret", "role": "write" }))
        .await
        .assert_redirect();
    let grant = TeamRepository::query()
        .filter(
            TeamRepository::repository_id.eq(Repository::first_where(
                Repository::organization_id.eq(organization.id) & Repository::name.eq("secret"),
            )
            .await?
            .expect("the repository exists")
            .id),
        )
        .first()
        .await?
        .expect("the grant exists");
    assert_eq!(grant.role, CollaboratorRole::Write);

    // Team membership now grants write: pages load and write actions work.
    app.get("/acme/secret").acting_as(&bob).await.assert_inertia();
    app.post("/acme/secret/issues")
        .acting_as(&bob)
        .form([("title", "Via team access"), ("body", "")])
        .await
        .assert_redirect();
    app.get("/acme/secret/edit").acting_as(&bob).await.assert_not_found();
    app.get("/acme/secret").acting_as(&dave).await.assert_not_found();

    // Updating the grant to admin lets the team administer the repository.
    app.post("/organizations/acme/teams/devs/repositories")
        .acting_as(&alice)
        .json(json!({ "repository": "secret", "role": "admin" }))
        .await
        .assert_redirect();
    app.get("/acme/secret/edit").acting_as(&bob).await.assert_inertia();

    // Revoking the grant removes access again (owner only).
    app.delete("/organizations/acme/teams/devs/repositories/secret")
        .acting_as(&bob)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.delete("/organizations/acme/teams/devs/repositories/secret")
        .acting_as(&alice)
        .json(json!({}))
        .await
        .assert_redirect();
    app.get("/acme/secret").acting_as(&bob).await.assert_not_found();
    assert_eq!(TeamRepository::query().count().await?, 0);

    // Removing the member from the team also removes the access the team granted.
    app.post("/organizations/acme/teams/devs/repositories")
        .acting_as(&alice)
        .json(json!({ "repository": "secret", "role": "read" }))
        .await
        .assert_redirect();
    app.get("/acme/secret").acting_as(&bob).await.assert_inertia();
    app.post("/organizations/acme/teams/devs/members")
        .acting_as(&alice)
        .json(json!({ "username": carol.username.clone(), "role": "member" }))
        .await
        .assert_redirect();
    app.get("/acme/secret").acting_as(&carol).await.assert_inertia();
    app.delete(format!("/organizations/acme/teams/devs/members/{}", carol.username))
        .acting_as(&alice)
        .json(json!({}))
        .await
        .assert_redirect();
    app.get("/acme/secret").acting_as(&carol).await.assert_not_found();

    // Removing an organization member drops their team memberships in that organization.
    app.delete(format!("/organizations/acme/members/{}", bob.username))
        .acting_as(&alice)
        .json(json!({}))
        .await
        .assert_redirect();
    assert_eq!(
        TeamMember::query()
            .filter(TeamMember::user_id.eq(bob.id))
            .count()
            .await?,
        0
    );
    app.get("/acme/secret").acting_as(&bob).await.assert_not_found();

    let _ = Visibility::Private;

    Ok(())
}
