use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{
    AuditLog, Issue, IssueState, Organization, OrganizationMember, OrganizationRole, PullRequest, PullRequestState,
    Repository, Team, User, Visibility,
};

async fn organization(owner: &User, slug: &str, name: &str) -> laravel::Result<Organization> {
    let organization = create!(Organization {
        slug: slug,
        name: name,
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
async fn organization_repositories_live_on_the_organization_path(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let organization = organization(&alice, "acme", "Acme").await?;
    app.post("/organizations/acme/members")
        .acting_as(&alice)
        .form([("username", bob.username.clone()), ("role", "member".to_owned())])
        .await
        .assert_redirect();

    // Only organization owners create organization repositories.
    app.post("/organizations/acme/repositories")
        .acting_as(&bob)
        .json(json!({ "name": "platform", "description": "Core", "visibility": "private" }))
        .await
        .assert_forbidden();
    app.post("/organizations/acme/repositories")
        .json(json!({ "name": "platform", "description": "Core", "visibility": "private" }))
        .await
        .assert_unauthorized();
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "platform", "description": "Core", "visibility": "private" }))
        .await
        .assert_redirect();
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "platform", "description": "", "visibility": "public" }))
        .await
        .assert_status(422);
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "open", "description": "", "visibility": "public" }))
        .await
        .assert_redirect();

    let platform = Repository::query()
        .filter(Repository::organization_id.eq(organization.id) & Repository::name.eq("platform"))
        .first()
        .await?
        .expect("the organization repository exists");
    assert_eq!(platform.owner_id, alice.id, "storage stays in the creator's namespace");
    assert_eq!(platform.organization_id, Some(organization.id));

    // A personal repository with the same name is a different namespace and is allowed.
    app.post("/repositories")
        .acting_as(&alice)
        .form([("name", "platform"), ("description", ""), ("visibility", "public")])
        .await
        .assert_redirect();
    assert_eq!(
        Repository::query()
            .filter(
                Repository::owner_id.eq(alice.id)
                    & Repository::organization_id.is_null()
                    & Repository::name.eq("platform"),
            )
            .count()
            .await?,
        1
    );

    // Organization pages resolve by slug: the organization owner administers, everyone reads
    // public repositories, and the private one stays hidden from guests, plain members and
    // outsiders alike.
    let page = app.get("/acme/platform").acting_as(&alice).await.assert_inertia();
    page.component("Repositories/Show")
        .equals("repository.name", "platform")
        .equals("owner.username", "acme")
        .equals("owner.name", "Acme");
    app.get("/acme/platform/edit").acting_as(&alice).await.assert_inertia();
    app.get("/acme/platform").await.assert_not_found();
    app.get("/acme/platform").acting_as(&bob).await.assert_not_found();
    app.get("/acme/platform").acting_as(&carol).await.assert_not_found();
    app.get("/acme/platform/edit").acting_as(&bob).await.assert_not_found();
    app.get("/acme/open")
        .await
        .assert_inertia()
        .equals("owner.username", "acme");

    // The organization page lists the repositories the viewer may see.
    app.get("/organizations/acme")
        .await
        .assert_inertia()
        .has_count("repositories", 1)
        .equals("repositories.0.name", "open");
    app.get("/organizations/acme")
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("repositories", 2)
        .equals("repositories.0.name", "open")
        .equals("repositories.1.name", "platform");

    // Renaming an organization repository checks names within the organization only.
    app.patch("/acme/platform/rename")
        .acting_as(&alice)
        .json(json!({ "name": "open" }))
        .await
        .assert_status(422);
    app.patch("/acme/platform/rename")
        .acting_as(&alice)
        .json(json!({ "name": "core" }))
        .await
        .assert_redirect();
    app.get("/acme/core").acting_as(&alice).await.assert_inertia();
    app.get("/acme/platform").acting_as(&alice).await.assert_not_found();

    // An organization with repositories cannot be deleted.
    app.delete("/organizations/acme")
        .acting_as(&alice)
        .json(json!({}))
        .await
        .assert_status(422);
    assert!(
        Organization::first_where(Organization::slug.eq("acme"))
            .await?
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn organization_members_need_a_grant_but_second_owners_administer(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let carol = User::factory().create().await?;
    let _organization = organization(&alice, "acme", "Acme").await?;
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "secret", "description": "", "visibility": "private" }))
        .await
        .assert_redirect();
    app.post("/organizations/acme/members")
        .acting_as(&alice)
        .form([("username", bob.username.clone()), ("role", "member".to_owned())])
        .await
        .assert_redirect();

    // A plain organization member has no implicit access to private repositories.
    app.get("/acme/secret").acting_as(&bob).await.assert_not_found();

    // An admin grant through the collaborator settings opens them.
    app.post("/acme/secret/settings/collaborators")
        .acting_as(&alice)
        .form([("username", bob.username.clone()), ("role", "write".to_owned())])
        .await
        .assert_redirect();
    app.get("/acme/secret").acting_as(&bob).await.assert_inertia();
    app.post("/acme/secret/issues")
        .acting_as(&bob)
        .form([("title", "From a collaborator"), ("body", "")])
        .await
        .assert_redirect();

    // Another organization owner administers every organization repository.
    app.post("/organizations/acme/members")
        .acting_as(&alice)
        .form([("username", carol.username.clone()), ("role", "owner".to_owned())])
        .await
        .assert_redirect();
    app.get("/acme/secret/edit").acting_as(&carol).await.assert_inertia();
    app.get("/acme/secret").acting_as(&carol).await.assert_inertia();

    // Registration can't take a slug that already names an organization.
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Acme Impostor"),
            ("username", "acme"),
            ("email", "impostor@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_back_with_errors(&["username"]);

    let _ = Visibility::Private;

    Ok(())
}

#[laravel::test]
async fn personal_repositories_transfer_to_an_owned_organization(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let organization = organization(&alice, "acme", "Acme").await?;

    app.post("/repositories")
        .acting_as(&alice)
        .form([("name", "lib"), ("description", ""), ("visibility", "public")])
        .await
        .assert_redirect();
    app.post("/repositories")
        .acting_as(&bob)
        .form([("name", "mine"), ("description", ""), ("visibility", "public")])
        .await
        .assert_redirect();
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "taken", "description": "", "visibility": "public" }))
        .await
        .assert_redirect();
    app.post("/repositories")
        .acting_as(&alice)
        .form([("name", "taken"), ("description", ""), ("visibility", "public")])
        .await
        .assert_redirect();

    // The request names exactly one target.
    app.post(format!("/{}/lib/transfer", alice.username))
        .acting_as(&alice)
        .json(json!({}))
        .await
        .assert_status(422);
    app.post(format!("/{}/lib/transfer", alice.username))
        .acting_as(&alice)
        .json(json!({ "username": bob.username.clone(), "organization": "acme" }))
        .await
        .assert_status(422);
    app.post(format!("/{}/lib/transfer", alice.username))
        .acting_as(&alice)
        .json(json!({ "organization": "no-such-org" }))
        .await
        .assert_status(422);

    // Transferring into an organization needs ownership of that organization.
    app.post(format!("/{}/mine/transfer", bob.username))
        .acting_as(&bob)
        .json(json!({ "organization": "acme" }))
        .await
        .assert_forbidden();
    // A name already used inside the organization is refused.
    app.post(format!("/{}/taken/transfer", alice.username))
        .acting_as(&alice)
        .json(json!({ "organization": "acme" }))
        .await
        .assert_status(422);

    app.post(format!("/{}/lib/transfer", alice.username))
        .acting_as(&alice)
        .json(json!({ "organization": "acme" }))
        .await
        .assert_redirect();
    let lib = Repository::first_where(Repository::organization_id.eq(organization.id) & Repository::name.eq("lib"))
        .await?
        .expect("the transferred repository belongs to the organization");
    assert_eq!(lib.owner_id, alice.id, "the storage namespace stays with the creator");
    app.get("/acme/lib").acting_as(&alice).await.assert_inertia();
    app.get(format!("/{}/lib", alice.username)).await.assert_not_found();
    assert!(
        AuditLog::query()
            .filter(AuditLog::action.eq("repository.transferred"))
            .exists()
            .await?
    );

    // Organization repositories cannot be moved to a user through this endpoint.
    app.post("/acme/lib/transfer")
        .acting_as(&alice)
        .json(json!({ "username": bob.username.clone() }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn organization_page_shows_dashboard_counts(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let organization = organization(&alice, "acme", "Acme").await?;
    app.post("/organizations/acme/repositories")
        .acting_as(&alice)
        .json(json!({ "name": "platform", "description": "Core", "visibility": "public" }))
        .await
        .assert_redirect();
    let repository =
        Repository::first_where(Repository::organization_id.eq(organization.id) & Repository::name.eq("platform"))
            .await?
            .expect("the organization repository exists");
    create!(Team {
        organization: &organization,
        slug: "core",
        name: "Core",
        description: None,
    })
    .await?;
    create!(Issue {
        repository: &repository,
        number: 1,
        title: "Open issue",
        body: None,
        state: IssueState::Open,
        author: &alice,
        closed_at: None,
    })
    .await?;
    create!(Issue {
        repository: &repository,
        number: 2,
        title: "Closed issue",
        body: None,
        state: IssueState::Closed,
        author: &alice,
        closed_at: None,
    })
    .await?;
    create!(PullRequest {
        repository: &repository,
        number: 1,
        title: "Open pull request",
        body: None,
        state: PullRequestState::Open,
        author: &alice,
        source_branch: "feature",
        target_branch: "main",
        merge_commit: None,
        merged_at: None,
        merged_by_id: None,
    })
    .await?;

    let page = app.get("/organizations/acme").await.assert_inertia();
    page.component("Organizations/Show")
        .equals("stats.members", 1)
        .equals("stats.repositories", 1)
        .equals("stats.teams", 1)
        .equals("stats.open_issues", 1)
        .equals("stats.open_pull_requests", 1);

    Ok(())
}
