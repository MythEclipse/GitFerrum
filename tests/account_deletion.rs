use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{
    Issue, IssueState, Organization, OrganizationMember, OrganizationRole, PersonalAccessToken, Repository, SshKey,
    User, Visibility,
};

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

#[laravel::test]
async fn deleting_an_account_anonymizes_it_and_revokes_access(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let bob_repo = bare_repository(&bob, "shared").await?;
    create!(Issue {
        repository: &bob_repo,
        number: 1,
        title: "Keep me",
        body: None,
        state: IssueState::Open,
        author: &alice,
        closed_at: None,
    })
    .await?;
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: &alice,
        name: "ci",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;
    create!(SshKey::factory() { user: &alice }).await?;

    // Confirmation must match the username and the password must be right.
    app.delete("/settings/account")
        .from("/settings")
        .acting_as(&alice)
        .form([
            ("confirmation", "wrong".to_owned()),
            ("password", "password".to_owned()),
        ])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);
    app.delete("/settings/account")
        .from("/settings")
        .acting_as(&alice)
        .form([
            ("confirmation", alice.username.clone()),
            ("password", "nope".to_owned()),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    // Owning a repository blocks deletion.
    let own_repo = bare_repository(&alice, "mine").await?;
    app.delete("/settings/account")
        .from("/settings")
        .acting_as(&alice)
        .form([
            ("confirmation", alice.username.clone()),
            ("password", "password".to_owned()),
        ])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);
    own_repo.delete().await?;

    // Being the last owner of an organization blocks deletion.
    let organization = create!(Organization {
        slug: "acme",
        name: "Acme",
        description: None,
        avatar_url: None,
    })
    .await?;
    let membership = create!(OrganizationMember {
        organization: &organization,
        user: &alice,
        role: OrganizationRole::Owner,
    })
    .await?;

    app.delete("/settings/account")
        .from("/settings")
        .acting_as(&alice)
        .form([
            ("confirmation", alice.username.clone()),
            ("password", "password".to_owned()),
        ])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);
    membership.delete().await?;

    // Now deletion goes through.
    let response = app
        .delete("/settings/account")
        .acting_as(&alice)
        .form([
            ("confirmation", alice.username.clone()),
            ("password", "password".to_owned()),
        ])
        .await;
    response.assert_redirect_to("/login");

    let ghost = User::first_where(User::id.eq(alice.id)).await?.expect("row kept");
    assert_eq!(ghost.username, format!("deleted-user-{}", alice.id));
    assert_eq!(ghost.email, format!("deleted-{}@deleted.invalid", alice.id));
    assert_eq!(ghost.name, "Deleted user");
    assert!(ghost.is_deleted());
    assert!(ghost.password.is_none());
    assert!(ghost.avatar_url.is_none());
    assert!(ghost.provider.is_none());

    // Authored issues stay attributable to the ghost row.
    let issue = Issue::first_where(Issue::repository_id.eq(bob_repo.id) & Issue::number.eq(1))
        .await?
        .expect("issue kept");
    assert_eq!(issue.author_id, alice.id);

    // Tokens and SSH keys are gone, the old profile is 404, and the old session is signed out.
    assert_eq!(
        PersonalAccessToken::query()
            .filter(PersonalAccessToken::user_id.eq(alice.id))
            .count()
            .await?,
        0
    );
    assert_eq!(SshKey::query().filter(SshKey::user_id.eq(alice.id)).count().await?, 0);
    app.get("/api/user")
        .header("authorization", format!("Bearer {}", generated.plaintext))
        .await
        .assert_status(401);
    app.get(format!("/users/{}", ghost.username)).await.assert_status(404);
    app.get("/dashboard")
        .acting_as(&ghost)
        .await
        .assert_redirect_contains("/login");
    app.post("/login")
        .from("/login")
        .form([("email", ghost.email.clone()), ("password", "password".to_owned())])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}
