use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{
    CollaboratorRole, Issue, IssueComment, IssueState, Label, Milestone, Repository, RepositoryCollaborator, User,
    Visibility,
};

async fn make_repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await
}

async fn open_issue(app: &Application, user: &User, repository: &Repository, title: &str) -> laravel::Result<Issue> {
    let owner = User::first_where(User::id.eq(repository.owner_id))
        .await?
        .expect("the owner exists");
    app.post(format!("/{}/{}/issues", owner.username, repository.name))
        .acting_as(user)
        .form([("title", title), ("body", "It works on my machine")])
        .await
        .assert_redirect();

    Issue::query()
        .filter(Issue::repository_id.eq(repository.id) & Issue::title.eq(title))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::from(std::io::Error::other("the issue was not created")))
}

#[laravel::test]
async fn a_signed_in_user_can_open_an_issue(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;

    let first = open_issue(&app, &reporter, &repository, "Crash on push").await?;
    assert_eq!(first.number, 1);
    assert_eq!(first.author_id, reporter.id);
    assert_eq!(first.state, IssueState::Open);

    let second = open_issue(&app, &reporter, &repository, "Docs are missing").await?;
    assert_eq!(second.number, 2);

    app.get(format!("/{}/forge/issues", owner.username))
        .await
        .assert_inertia()
        .component("Repositories/Issues")
        .has_count("issues", 2)
        .equals("open_count", 2)
        .equals("closed_count", 0);

    app.get(format!("/{}/forge/issues/1", owner.username))
        .acting_as(&reporter)
        .await
        .assert_inertia()
        .component("Repositories/IssueShow")
        .equals("issue.number", 1)
        .equals("issue.title", "Crash on push")
        .equals("can_edit", true);

    Ok(())
}

#[laravel::test]
async fn guests_can_read_issues_but_not_open_them(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let reporter = User::factory().create().await?;
    open_issue(&app, &reporter, &repository, "Public issue").await?;

    app.get(format!("/{}/forge/issues", owner.username)).await.assert_ok();
    app.get(format!("/{}/forge/issues/1", owner.username)).await.assert_ok();

    app.get(format!("/{}/forge/issues/new", owner.username))
        .await
        .assert_redirect_contains("/login");
    app.post(format!("/{}/forge/issues", owner.username))
        .form([("title", "Guest issue")])
        .await
        .assert_redirect_contains("/login");

    Ok(())
}

#[laravel::test]
async fn private_repository_issues_are_hidden_from_others(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let _repository = make_repository(&owner, "secret", Visibility::Private).await?;

    app.get(format!("/{}/secret/issues", owner.username))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get(format!("/{}/secret/issues", owner.username))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_author_or_a_writer_can_edit_an_issue(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let writer = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &writer,
        role: CollaboratorRole::Write,
    })
    .await?;
    open_issue(&app, &reporter, &repository, "Typo").await?;

    let url = format!("/{}/forge/issues/1", owner.username);

    app.patch(&url)
        .acting_as(&reader)
        .json(json!({ "title": "Hijacked", "body": "nope" }))
        .await
        .assert_forbidden();

    app.patch(&url)
        .acting_as(&reporter)
        .json(json!({ "title": "Fixed title", "body": "Updated body" }))
        .await
        .assert_redirect_to(&url);

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id) & Issue::number.eq(1))
        .await?
        .expect("issue exists");
    assert_eq!(issue.title, "Fixed title");
    assert_eq!(issue.body.as_deref(), Some("Updated body"));

    app.patch(&url)
        .acting_as(&writer)
        .json(json!({ "title": "Writer edit" }))
        .await
        .assert_redirect_to(&url);

    app.get(format!("{url}/edit"))
        .acting_as(&reader)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn closing_and_reopening_an_issue(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    open_issue(&app, &reporter, &repository, "Needs closing").await?;

    let state_url = format!("/{}/forge/issues/1/state", owner.username);
    let list_url = format!("/{}/forge/issues", owner.username);

    app.patch(&state_url)
        .acting_as(&owner)
        .json(json!({ "state": "closed" }))
        .await
        .assert_redirect();

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id) & Issue::number.eq(1))
        .await?
        .expect("issue exists");
    assert_eq!(issue.state, IssueState::Closed);
    assert!(issue.closed_at.is_some());

    app.get(&list_url)
        .await
        .assert_inertia()
        .has_count("issues", 0)
        .equals("open_count", 0)
        .equals("closed_count", 1);
    app.get(format!("{list_url}?state=closed"))
        .await
        .assert_inertia()
        .has_count("issues", 1);

    app.patch(&state_url)
        .acting_as(&owner)
        .json(json!({ "state": "open" }))
        .await
        .assert_redirect();

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id) & Issue::number.eq(1))
        .await?
        .expect("issue exists");
    assert_eq!(issue.state, IssueState::Open);
    assert!(issue.closed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn labels_can_be_created_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let base = format!("/{}/forge", owner.username);

    app.post(format!("{base}/labels"))
        .acting_as(&reader)
        .form([("name", "bug"), ("color", "d73a4a")])
        .await
        .assert_forbidden();

    app.post(format!("{base}/labels"))
        .acting_as(&owner)
        .form([
            ("name", "bug"),
            ("color", "#D73A4A"),
            ("description", "Something broken"),
        ])
        .await
        .assert_redirect();

    let label = Label::first_where(Label::repository_id.eq(repository.id))
        .await?
        .expect("label exists");
    assert_eq!(label.name, "bug");
    assert_eq!(label.color, "d73a4a");
    assert_eq!(label.description.as_deref(), Some("Something broken"));

    app.post(format!("{base}/labels"))
        .acting_as(&owner)
        .from(&format!("{base}/labels"))
        .form([("name", "bug"), ("color", "ededed")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.post(format!("{base}/labels"))
        .acting_as(&owner)
        .from(&format!("{base}/labels"))
        .form([("name", "broken"), ("color", "not-a-colour")])
        .await
        .assert_redirect_back_with_errors(&["color"]);

    app.patch(format!("{base}/labels/{}", label.id))
        .acting_as(&owner)
        .form([("name", "defect"), ("color", "0075ca"), ("description", "")])
        .await
        .assert_redirect();

    let label = Label::first_where(Label::id.eq(label.id)).await?.expect("label exists");
    assert_eq!(label.name, "defect");
    assert_eq!(label.color, "0075ca");
    assert!(label.description.is_none());

    app.delete(format!("{base}/labels/{}", label.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert!(Label::first_where(Label::id.eq(label.id)).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn an_issue_keeps_the_labels_assignees_and_milestone_it_was_given(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let other_repository = make_repository(&owner, "other", Visibility::Public).await?;
    let issue = open_issue(&app, &reporter, &repository, "Tagged issue").await?;

    let bug = create!(Label::factory() { repository: &repository, name: "bug", color: "d73a4a" }).await?;
    let foreign = create!(Label::factory() { repository: &other_repository, name: "other", color: "ededed" }).await?;
    let milestone = create!(Milestone::factory() { repository: &repository, title: "v1.0" }).await?;
    let foreign_milestone = create!(Milestone::factory() { repository: &other_repository, title: "v2.0" }).await?;

    let url = format!("/{}/forge/issues/1", owner.username);

    app.patch(&url)
        .acting_as(&owner)
        .json(json!({
            "title": "Tagged issue",
            "body": "It works on my machine",
            "label_ids": [bug.id],
            "assignee_ids": [owner.id],
            "milestone_id": milestone.id,
        }))
        .await
        .assert_redirect_to(&url);

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("issue.labels.0.name", "bug")
        .equals("issue.assignees.0.username", owner.username.clone())
        .equals("issue.milestone.title", "v1.0");

    let issue = Issue::first_where(Issue::id.eq(issue.id)).await?.expect("issue exists");
    assert_eq!(issue.milestone_id, Some(milestone.id));

    app.patch(&url)
        .acting_as(&owner)
        .json(json!({ "title": "Tagged issue", "label_ids": [foreign.id] }))
        .await
        .assert_status(422);
    app.patch(&url)
        .acting_as(&owner)
        .json(json!({ "title": "Tagged issue", "milestone_id": foreign_milestone.id }))
        .await
        .assert_status(422);
    app.patch(&url)
        .acting_as(&owner)
        .json(json!({ "title": "Tagged issue", "assignee_ids": [outsider.id] }))
        .await
        .assert_status(422);

    app.patch(&url)
        .acting_as(&owner)
        .json(json!({ "title": "Tagged issue", "label_ids": [], "assignee_ids": [], "milestone_id": null }))
        .await
        .assert_redirect_to(&url);

    let cleared = Issue::query()
        .filter(Issue::id.eq(issue.id))
        .with(Issue::labels)
        .with(Issue::assignees)
        .first()
        .await?
        .expect("issue exists");
    assert!(cleared.labels.is_empty());
    assert!(cleared.assignees.is_empty());
    assert!(cleared.milestone_id.is_none());

    Ok(())
}

#[laravel::test]
async fn issues_can_be_filtered_by_label_and_assignee(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let bug = create!(Label::factory() { repository: &repository, name: "bug", color: "d73a4a" }).await?;

    let labelled = open_issue(&app, &owner, &repository, "Bug report").await?;
    open_issue(&app, &owner, &repository, "Feature request").await?;
    labelled.labels().attach([bug.id]).await?;
    labelled.assignees().attach([owner.id]).await?;

    let base = format!("/{}/forge/issues", owner.username);

    app.get(format!("{base}?label={}", bug.id))
        .await
        .assert_inertia()
        .has_count("issues", 1)
        .equals("issues.0.title", "Bug report");

    app.get(format!("{base}?assignee={}", owner.id))
        .await
        .assert_inertia()
        .has_count("issues", 1)
        .equals("issues.0.title", "Bug report");

    root_probe(&app, &base).await;
    Ok(())
}

async fn root_probe(app: &Application, base: &str) {
    app.get(base)
        .await
        .assert_inertia()
        .has_count("issues", 2)
        .equals("issues.0.title", "Feature request");
}

#[laravel::test]
async fn comments_can_be_added_and_deleted(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let bystander = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    open_issue(&app, &reporter, &repository, "Discuss me").await?;
    let issue_url = format!("/{}/forge/issues/1", owner.username);
    let comments_url = format!("{issue_url}/comments");

    app.post(&comments_url)
        .acting_as(&reader)
        .form([("body", "I see this too")])
        .await
        .assert_redirect_to(&issue_url);

    let comment = IssueComment::query()
        .filter(IssueComment::issue_id.eq(Issue::first_where(Issue::number.eq(1)).await?.unwrap().id))
        .first()
        .await?
        .expect("comment exists");
    assert_eq!(comment.user_id, reader.id);

    app.get(&issue_url)
        .acting_as(&bystander)
        .await
        .assert_inertia()
        .has_count("comments", 1)
        .equals("comments.0.author.username", reader.username.clone())
        .equals("comments.0.can_delete", false);
    app.get(&issue_url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("comments.0.can_delete", true);

    app.delete(format!("{comments_url}/{}", comment.id))
        .acting_as(&reporter)
        .await
        .assert_forbidden();

    app.delete(format!("{comments_url}/{}", comment.id))
        .acting_as(&reader)
        .await
        .assert_redirect_to(&issue_url);
    assert!(
        IssueComment::first_where(IssueComment::id.eq(comment.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn milestones_can_be_created_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    let base = format!("/{}/forge", owner.username);
    open_issue(&app, &owner, &repository, "In a milestone").await?;

    app.post(format!("{base}/milestones"))
        .acting_as(&owner)
        .form([
            ("title", "v1.0"),
            ("description", "First release"),
            ("due_on", "2026-12-31"),
        ])
        .await
        .assert_redirect();

    let milestone = Milestone::first_where(Milestone::repository_id.eq(repository.id))
        .await?
        .expect("milestone exists");
    assert_eq!(milestone.title, "v1.0");
    assert_eq!(
        milestone.due_on.map(|date| date.to_string()),
        Some("2026-12-31".to_owned())
    );
    assert!(!milestone.is_closed());

    app.patch(format!("{base}/issues/1"))
        .acting_as(&owner)
        .json(json!({ "title": "In a milestone", "milestone_id": milestone.id }))
        .await
        .assert_redirect();

    app.get(format!("{base}/milestones"))
        .await
        .assert_inertia()
        .component("Repositories/Milestones")
        .has_count("milestones", 1)
        .equals("milestones.0.issue_count", 1);

    app.patch(format!("{base}/milestones/{}", milestone.id))
        .acting_as(&owner)
        .form([("title", "v1.0 final"), ("due_on", "2027-01-15"), ("closed", "true")])
        .await
        .assert_redirect();

    let milestone = Milestone::first_where(Milestone::id.eq(milestone.id))
        .await?
        .expect("milestone exists");
    assert_eq!(milestone.title, "v1.0 final");
    assert!(milestone.is_closed());

    app.post(format!("{base}/milestones"))
        .acting_as(&owner)
        .from(&format!("{base}/milestones"))
        .form([("title", "bad date"), ("due_on", "next week")])
        .await
        .assert_redirect_back_with_errors(&["due_on"]);

    app.delete(format!("{base}/milestones/{}", milestone.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id))
        .await?
        .expect("issue exists");
    assert!(
        issue.milestone_id.is_none(),
        "deleting a milestone clears the issue's milestone"
    );

    Ok(())
}

#[laravel::test]
async fn only_an_admin_can_delete_an_issue(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reporter = User::factory().create().await?;
    let repository = make_repository(&owner, "forge", Visibility::Public).await?;
    open_issue(&app, &reporter, &repository, "Delete me").await?;
    let url = format!("/{}/forge/issues/1", owner.username);

    app.delete(&url).acting_as(&reporter).await.assert_forbidden();
    app.delete(&url).acting_as(&owner).await.assert_redirect();

    assert!(
        Issue::first_where(Issue::repository_id.eq(repository.id))
            .await?
            .is_none()
    );
    app.get(&url).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn archived_repositories_are_read_only(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = make_repository(&owner, "frozen", Visibility::Public).await?;
    open_issue(&app, &owner, &repository, "Closed for business").await?;

    let mut archived = create!(Repository::factory() {
        owner: &owner,
        name: "archived",
        visibility: Visibility::Public,
    })
    .await?;
    let closed_at: laravel::time::Timestamp = laravel::now().into();
    laravel::model::update!(archived {
        archived_at: Some(closed_at)
    })
    .await?;

    app.post(format!("/{}/archived/issues", owner.username))
        .acting_as(&owner)
        .json(json!({ "title": "Too late" }))
        .await
        .assert_forbidden();
    app.get(format!("/{}/archived/issues/new", owner.username))
        .acting_as(&owner)
        .await
        .assert_forbidden();

    app.patch(format!("/{}/frozen/issues/1/state", owner.username))
        .acting_as(&owner)
        .json(json!({ "state": "closed" }))
        .await
        .assert_redirect();

    Ok(())
}
