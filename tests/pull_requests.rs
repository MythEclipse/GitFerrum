use gix::bstr::ByteSlice;
use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{browse, engine, storage};
use app::models::{
    BranchProtection, CollaboratorRole, Notification, NotificationKind, PullRequest, PullRequestComment,
    PullRequestReview, PullRequestState, Repository, RepositoryCollaborator, ReviewState, User, Visibility,
};

fn signature() -> gix::actor::Signature {
    gix::actor::Signature {
        name: "Ada Lovelace".into(),
        email: "ada@example.com".into(),
        time: gix::date::Time {
            seconds: 1_700_000_000,
            offset: 0,
        },
    }
}

/// Writes a commit holding `files` and points `reference` at it. With a `parent`, the reference
/// must currently point at that parent; without one it must not exist yet.
fn commit(
    repository: &Repository,
    reference: &str,
    parent: Option<ObjectId>,
    files: &[(&str, &str)],
    message: &str,
) -> laravel::Result<ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let mut entries = Vec::new();
    for (name, content) in files {
        let blob = repo.write_blob(content.as_bytes())?.detach();
        entries.push(gix::objs::tree::Entry {
            mode: gix::objs::tree::EntryKind::Blob.into(),
            filename: gix::bstr::BString::from(*name),
            oid: blob,
        });
    }
    let tree = repo.write_object(&gix::objs::Tree { entries })?.detach();
    let object = gix::objs::Commit {
        tree,
        parents: parent.into_iter().collect(),
        author: signature(),
        committer: signature(),
        encoding: None,
        message: format!("{message}\n").into(),
        extra_headers: Vec::new(),
    };
    let id = repo.write_object(&object)?.detach();

    let name = gix::refs::FullName::try_from(reference.to_owned()).unwrap();
    // An existing branch must still point at `parent`; a new branch is created outright.
    let previous = match repo.try_find_reference(reference)? {
        Some(existing) => {
            let current = existing.id().detach();
            assert_eq!(Some(current), parent, "updating {reference} must extend its head");
            gix::refs::transaction::PreviousValue::MustExistAndMatch(current.into())
        }
        None => gix::refs::transaction::PreviousValue::MustNotExist,
    };
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        name,
        id,
        previous,
        "test commit",
    ))?;

    Ok(id)
}

fn delete_branch(repository: &Repository, branch: &str) -> laravel::Result<()> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let name = gix::refs::FullName::try_from(format!("refs/heads/{branch}")).unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::delete(
        name,
        gix::refs::transaction::PreviousValue::Any,
    ))?;

    Ok(())
}

fn head(repository: &Repository, branch: &str) -> laravel::Result<Option<ObjectId>> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    Ok(engine::resolve_commit(&repo, &format!("refs/heads/{branch}"))?)
}

fn parent_count(repository: &Repository, id: ObjectId) -> laravel::Result<usize> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    Ok(repo.find_commit(id)?.parent_ids().count())
}

fn read_file_at(repository: &Repository, commit: ObjectId, path: &str) -> laravel::Result<String> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;

    Ok(browse::read_raw(&repo, commit, path)?
        .map(|(_, bytes)| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default())
}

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

/// A repository whose `main` branch has one commit (`README.md` = `main`).
async fn seeded_repository(owner: &User) -> laravel::Result<Repository> {
    let repository = bare_repository(owner, "forge", Visibility::Public).await?;
    commit(
        &repository,
        "refs/heads/main",
        None,
        &[("README.md", "base\n")],
        "Initial commit",
    )?;

    Ok(repository)
}

async fn open_pull(app: &Application, user: &User, repository: &Repository) -> laravel::Result<PullRequest> {
    let owner = User::first_where(User::id.eq(repository.owner_id))
        .await?
        .expect("the owner exists");
    app.post(format!("/{}/forge/pulls", owner.username))
        .acting_as(user)
        .form([
            ("title", "Add a feature"),
            ("body", "Adds the feature file"),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect();

    PullRequest::query()
        .filter(PullRequest::repository_id.eq(repository.id))
        .order_by(PullRequest::id.desc())
        .first()
        .await?
        .ok_or_else(|| laravel::Error::from(std::io::Error::other("the pull request was not created")))
}

#[laravel::test]
async fn opening_a_pull_request_shows_its_commits_and_diff(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let contributor = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Document the feature",
    )?;

    let pull = open_pull(&app, &contributor, &repository).await?;
    assert_eq!(pull.number, 1);
    assert_eq!(pull.state, PullRequestState::Open);
    assert_eq!(pull.author_id, contributor.id);
    assert_eq!(pull.source_branch, "feature");
    assert_eq!(pull.target_branch, "main");

    app.get(format!("/{}/forge/pulls/1", owner.username))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Repositories/PullRequestShow")
        .equals("pull_request.title", "Add a feature")
        .equals("mergeability.label", "fast-forward")
        .equals("can_merge", true)
        .has_count("commits", 1)
        .equals("commits.0.title", "Document the feature")
        .has_count("changes", 1)
        .equals("changes.0.path", "README.md");

    app.get(format!("/{}/forge/pulls", owner.username))
        .acting_as(&contributor)
        .await
        .assert_inertia()
        .component("Repositories/PullRequests")
        .has_count("pulls", 1)
        .equals("open_count", 1)
        .equals("closed_count", 0);

    Ok(())
}

#[laravel::test]
async fn guests_can_read_pull_requests_but_not_open_them(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let contributor = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    open_pull(&app, &contributor, &repository).await?;

    app.get(format!("/{}/forge/pulls", owner.username)).await.assert_ok();
    app.get(format!("/{}/forge/pulls/1", owner.username)).await.assert_ok();
    app.get(format!("/{}/forge/pulls/1", owner.username))
        .await
        .assert_inertia()
        .equals("can_edit", false)
        .equals("can_merge", false);

    app.get(format!("/{}/forge/pulls/new", owner.username))
        .await
        .assert_redirect_contains("/login");
    app.post(format!("/{}/forge/pulls", owner.username))
        .form([
            ("title", "Guest pull"),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect_contains("/login");

    Ok(())
}

#[laravel::test]
async fn pull_request_creation_validates_branches(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let main = head(&repository, "main")?.unwrap();
    commit(
        &repository,
        "refs/heads/feature",
        Some(main),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    let url = format!("/{}/forge/pulls", owner.username);

    app.post(&url)
        .acting_as(&owner)
        .from(&url)
        .form([
            ("title", "Same branch"),
            ("source_branch", "main"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect_back_with_errors(&["target_branch"]);

    app.post(&url)
        .acting_as(&owner)
        .from(&url)
        .form([
            ("title", "Missing branch"),
            ("source_branch", "nope"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect_back_with_errors(&["source_branch"]);

    app.post(&url)
        .acting_as(&owner)
        .from(&url)
        .form([
            ("title", "Bad name"),
            ("source_branch", "feat..ure"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect_back_with_errors(&["source_branch"]);

    app.post(&url)
        .acting_as(&owner)
        .from(&url)
        .form([
            ("title", "Valid"),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect();

    app.post(&url)
        .acting_as(&owner)
        .from(&url)
        .form([
            ("title", "Duplicate"),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect_back_with_errors(&["source_branch"]);

    Ok(())
}

#[laravel::test]
async fn a_merge_commit_joins_diverged_branches(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    let feature = commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "base\n"), ("feature.txt", "new feature\n")],
        "Add feature file",
    )?;
    let on_main = commit(
        &repository,
        "refs/heads/main",
        Some(base),
        &[("README.md", "base\n"), ("notes.txt", "notes\n")],
        "Add notes file",
    )?;

    let pull = open_pull(&app, &owner, &repository).await?;
    let show_url = format!("/{}/forge/pulls/1", owner.username);
    let merge_url = format!("{show_url}/merge");

    app.get(&show_url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("mergeability.label", "mergeable")
        .equals("can_merge", true);

    app.post(&merge_url)
        .acting_as(&reader)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_forbidden();

    app.post(&merge_url)
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect_to(&show_url);

    let merged = PullRequest::first_where(PullRequest::id.eq(pull.id))
        .await?
        .expect("the pull request exists");
    assert_eq!(merged.state, PullRequestState::Merged);
    assert!(merged.merged_at.is_some());
    assert_eq!(merged.merged_by_id, Some(owner.id));
    let merge_commit = merged.merge_commit.as_deref().expect("a merge commit is recorded");
    assert_eq!(
        Some(merge_commit),
        head(&repository, "main")?.map(|id| id.to_string()).as_deref()
    );

    let head_id = head(&repository, "main")?.unwrap();
    assert_eq!(parent_count(&repository, head_id)?, 2);
    assert_eq!(read_file_at(&repository, head_id, "feature.txt")?, "new feature\n");
    assert_eq!(read_file_at(&repository, head_id, "notes.txt")?, "notes\n");
    assert_ne!(head_id, on_main);
    assert_ne!(head_id, feature);

    app.post(&merge_url)
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);

    app.post(&merge_url)
        .acting_as(&owner)
        .json(json!({ "strategy": "unknown" }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn squash_merge_produces_one_commit_on_the_target(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    let first = commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "step 1\n")],
        "Step one",
    )?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(first),
        &[("README.md", "step 2\n")],
        "Step two",
    )?;

    let pull = open_pull(&app, &owner, &repository).await?;
    app.post(format!("/{}/forge/pulls/1/merge", owner.username))
        .acting_as(&owner)
        .json(json!({ "strategy": "squash" }))
        .await
        .assert_redirect();

    let merged = PullRequest::first_where(PullRequest::id.eq(pull.id))
        .await?
        .expect("the pull request exists");
    let head_id = head(&repository, "main")?.unwrap();
    assert_eq!(merged.merge_commit.as_deref(), Some(head_id.to_string().as_str()));
    assert_eq!(parent_count(&repository, head_id)?, 1);
    assert_eq!(read_file_at(&repository, head_id, "README.md")?, "step 2\n");
    assert_ne!(head_id, first);

    Ok(())
}

#[laravel::test]
async fn rebase_merge_replays_each_commit_onto_the_target(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    let main_tip = commit(
        &repository,
        "refs/heads/main",
        Some(base),
        &[("README.md", "base\n"), ("notes.txt", "notes\n")],
        "Main moves on",
    )?;
    let first = commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "step 1\n")],
        "Step one",
    )?;
    let second = commit(
        &repository,
        "refs/heads/feature",
        Some(first),
        &[("README.md", "step 2\n")],
        "Step two",
    )?;

    let pull = open_pull(&app, &owner, &repository).await?;
    app.post(format!("/{}/forge/pulls/1/merge", owner.username))
        .acting_as(&owner)
        .json(json!({ "strategy": "rebase" }))
        .await
        .assert_redirect();

    let merged = PullRequest::first_where(PullRequest::id.eq(pull.id))
        .await?
        .expect("the pull request exists");
    assert_eq!(merged.state, PullRequestState::Merged);
    let head_id = head(&repository, "main")?.unwrap();
    assert_eq!(merged.merge_commit.as_deref(), Some(head_id.to_string().as_str()));
    assert_ne!(head_id, second, "the replayed commits are new commits");
    assert_eq!(parent_count(&repository, head_id)?, 1);
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let head_commit = repo.find_commit(head_id)?;
    let parent_commit = head_commit.parent_ids().next().unwrap().detach();
    assert_eq!(repo.find_commit(parent_commit)?.message_raw()?.to_str()?, "Step one\n");
    assert_eq!(head_commit.message_raw()?.to_str()?, "Step two\n");
    let first_replayed = repo.find_commit(parent_commit)?;
    assert_eq!(
        first_replayed.parent_ids().next().unwrap().detach(),
        repo.find_commit(main_tip)?.id,
        "the first replayed commit sits on the target's tip"
    );
    assert_eq!(head_commit.author()?.name, "Ada Lovelace");
    assert_eq!(read_file_at(&repository, head_id, "README.md")?, "step 2\n");
    assert_eq!(read_file_at(&repository, head_id, "notes.txt")?, "notes\n");

    Ok(())
}

#[laravel::test]
async fn a_rebased_pull_request_stops_when_a_commit_conflicts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    commit(
        &repository,
        "refs/heads/main",
        Some(base),
        &[("README.md", "main side\n")],
        "Main side",
    )?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "feature side\n")],
        "Feature side",
    )?;

    let pull = open_pull(&app, &owner, &repository).await?;
    let main_before = head(&repository, "main")?.unwrap();
    app.post(format!("/{}/forge/pulls/1/merge", owner.username))
        .acting_as(&owner)
        .json(json!({ "strategy": "rebase" }))
        .await
        .assert_status(422);

    assert_eq!(head(&repository, "main")?, Some(main_before));
    assert_eq!(
        PullRequest::first_where(PullRequest::id.eq(pull.id))
            .await?
            .expect("the pull request exists")
            .state,
        PullRequestState::Open
    );

    Ok(())
}

#[laravel::test]
async fn a_fast_forward_merge_moves_the_target_to_the_source(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    let feature = commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "feature\n")],
        "Feature",
    )?;

    let pull = open_pull(&app, &owner, &repository).await?;
    app.post(format!("/{}/forge/pulls/1/merge", owner.username))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect();

    assert_eq!(head(&repository, "main")?, Some(feature));
    let merged = PullRequest::first_where(PullRequest::id.eq(pull.id))
        .await?
        .expect("the pull request exists");
    assert_eq!(merged.merge_commit.as_deref(), Some(feature.to_string().as_str()));

    Ok(())
}

#[laravel::test]
async fn conflicting_pull_requests_say_so_and_refuse_to_merge(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "feature\n")],
        "Feature edit",
    )?;
    commit(
        &repository,
        "refs/heads/main",
        Some(base),
        &[("README.md", "main\n")],
        "Main edit",
    )?;

    open_pull(&app, &owner, &repository).await?;
    let show_url = format!("/{}/forge/pulls/1", owner.username);

    app.get(&show_url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("mergeability.label", "conflicting")
        .equals("mergeability.conflicts.0", "README.md")
        .equals("can_merge", false);

    app.post(format!("{show_url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);

    let main = head(&repository, "main")?.unwrap();
    assert_eq!(read_file_at(&repository, main, "README.md")?, "main\n");
    assert!(
        PullRequest::first_where(PullRequest::repository_id.eq(repository.id))
            .await?
            .expect("the pull request exists")
            .is_open()
    );

    Ok(())
}

#[laravel::test]
async fn only_an_author_or_writer_can_edit_or_close_a_pull_request(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let writer = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &writer,
        role: CollaboratorRole::Write,
    })
    .await?;
    open_pull(&app, &author, &repository).await?;

    let url = format!("/{}/forge/pulls/1", owner.username);

    app.patch(&url)
        .acting_as(&reader)
        .json(json!({ "title": "Hijacked", "body": "nope" }))
        .await
        .assert_forbidden();
    app.patch(&url)
        .acting_as(&author)
        .json(json!({ "title": "Better title", "body": "Better body" }))
        .await
        .assert_redirect_to(&url);
    let pull = PullRequest::first_where(PullRequest::repository_id.eq(repository.id))
        .await?
        .expect("the pull request exists");
    assert_eq!(pull.title, "Better title");

    app.get(format!("{url}/edit"))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.get(format!("{url}/edit")).acting_as(&writer).await.assert_ok();

    app.patch(format!("{url}/state"))
        .acting_as(&reader)
        .json(json!({ "state": "closed" }))
        .await
        .assert_forbidden();
    app.patch(format!("{url}/state"))
        .acting_as(&writer)
        .json(json!({ "state": "closed" }))
        .await
        .assert_redirect();

    let pull = PullRequest::first_where(PullRequest::repository_id.eq(repository.id))
        .await?
        .expect("the pull request exists");
    assert_eq!(pull.state, PullRequestState::Closed);

    app.post(format!("{url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);

    app.patch(format!("{url}/state"))
        .acting_as(&writer)
        .json(json!({ "state": "open" }))
        .await
        .assert_redirect();
    app.patch(format!("{url}/state"))
        .acting_as(&writer)
        .json(json!({ "state": "merged" }))
        .await
        .assert_status(422);

    app.get(format!("/{}/forge/pulls?state=closed", owner.username))
        .await
        .assert_inertia()
        .has_count("pulls", 0);

    Ok(())
}

#[laravel::test]
async fn pull_request_comments_can_be_added_and_deleted(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    open_pull(&app, &author, &repository).await?;
    let url = format!("/{}/forge/pulls/1", owner.username);
    let comments = format!("{url}/comments");

    app.post(&comments)
        .acting_as(&reader)
        .form([("body", "Looks good to me")])
        .await
        .assert_redirect_to(&url);

    let comment = PullRequestComment::query()
        .filter(
            PullRequestComment::pull_request_id.eq(PullRequest::first_where(
                PullRequest::repository_id.eq(repository.id),
            )
            .await?
            .expect("the pull request exists")
            .id),
        )
        .first()
        .await?
        .expect("the comment exists");
    assert_eq!(comment.user_id, reader.id);

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("comments", 1)
        .equals("comments.0.author.username", reader.username.clone())
        .equals("comments.0.can_delete", true);

    app.delete(format!("{comments}/{}", comment.id))
        .acting_as(&author)
        .await
        .assert_forbidden();

    app.delete(format!("{comments}/{}", comment.id))
        .acting_as(&reader)
        .await
        .assert_redirect_to(&url);
    assert!(
        PullRequestComment::first_where(PullRequestComment::id.eq(comment.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn a_missing_branch_is_reported_instead_of_failing(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    open_pull(&app, &owner, &repository).await?;
    delete_branch(&repository, "feature")?;

    app.get(format!("/{}/forge/pulls/1", owner.username))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("branch_missing", true)
        .equals("can_merge", false)
        .has_count("changes", 0);

    app.post(format!("/{}/forge/pulls/1/merge", owner.username))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn only_an_admin_can_delete_a_pull_request(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    open_pull(&app, &author, &repository).await?;
    let url = format!("/{}/forge/pulls/1", owner.username);

    app.delete(&url).acting_as(&author).await.assert_forbidden();
    app.delete(&url).acting_as(&owner).await.assert_redirect();

    assert!(
        PullRequest::first_where(PullRequest::repository_id.eq(repository.id))
            .await?
            .is_none()
    );
    app.get(&url).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn private_repository_pulls_are_hidden_from_others(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = bare_repository(&owner, "secret", Visibility::Private).await?;
    let _ = repository;

    app.get(format!("/{}/secret/pulls", owner.username))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get(format!("/{}/secret/pulls", owner.username))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn reviews_can_be_submitted_changed_and_dismissed(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let reviewer = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    let pull = open_pull(&app, &author, &repository).await?;
    let url = format!("/{}/forge/pulls/1", owner.username);
    let reviews_url = format!("{url}/reviews");

    app.post(&reviews_url)
        .acting_as(&reviewer)
        .json(json!({ "state": "approved", "body": "Looks good" }))
        .await
        .assert_redirect_to(&url);

    let review = PullRequestReview::first_where(PullRequestReview::pull_request_id.eq(pull.id))
        .await?
        .expect("a review exists");
    assert_eq!(review.state, ReviewState::Approved);
    assert_eq!(review.user_id, reviewer.id);
    assert!(review.is_active());

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("reviews", 1)
        .equals("reviews.0.state", "approved")
        .equals("reviews.0.reviewer.username", reviewer.username.clone())
        .equals("reviews.0.can_dismiss", true)
        .equals("changes_requested", false)
        .equals("can_merge", true);

    app.post(&reviews_url)
        .acting_as(&author)
        .json(json!({ "state": "approved" }))
        .await
        .assert_status(422);

    app.post(&reviews_url)
        .acting_as(&reviewer)
        .json(json!({ "state": "changes_requested", "body": "Please rename the file" }))
        .await
        .assert_redirect_to(&url);

    let reviews = PullRequestReview::query()
        .filter(PullRequestReview::pull_request_id.eq(pull.id))
        .count()
        .await?;
    assert_eq!(reviews, 1, "a new verdict replaces the reviewer's earlier one");
    let review = PullRequestReview::first_where(PullRequestReview::pull_request_id.eq(pull.id))
        .await?
        .expect("the review exists");
    assert_eq!(review.state, ReviewState::ChangesRequested);

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("changes_requested", true)
        .equals("can_merge", false);

    app.post(format!("{url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);
    assert_eq!(head(&repository, "main")?, Some(base));

    app.delete(format!("{reviews_url}/{}", review.id))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.delete(format!("{reviews_url}/{}", review.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    let review = PullRequestReview::first_where(PullRequestReview::id.eq(review.id))
        .await?
        .expect("the review is kept for history");
    assert!(review.dismissed_at.is_some());
    assert_eq!(review.dismissed_by_id, Some(owner.id));

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("reviews.0.dismissed", true)
        .equals("reviews.0.can_dismiss", false)
        .equals("changes_requested", false)
        .equals("can_merge", true);

    app.post(format!("{url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect_to(&url);
    let merged = PullRequest::first_where(PullRequest::id.eq(pull.id))
        .await?
        .expect("the pull request exists");
    assert_eq!(merged.state, PullRequestState::Merged);

    app.post(&reviews_url)
        .acting_as(&reviewer)
        .json(json!({ "state": "approved" }))
        .await
        .assert_status(422);
    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("can_review", false);

    Ok(())
}

#[laravel::test]
async fn reviews_need_an_open_pull_request_and_a_known_verdict(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let reviewer = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    let _pull = open_pull(&app, &author, &repository).await?;
    let url = format!("/{}/forge/pulls/1", owner.username);
    let reviews_url = format!("{url}/reviews");

    app.post(&reviews_url)
        .acting_as(&reviewer)
        .json(json!({ "state": "commented" }))
        .await
        .assert_status(422);

    app.patch(format!("{url}/state"))
        .acting_as(&author)
        .json(json!({ "state": "closed" }))
        .await
        .assert_redirect();
    app.get(&url)
        .acting_as(&reviewer)
        .await
        .assert_inertia()
        .equals("can_review", false);
    app.post(&reviews_url)
        .acting_as(&reviewer)
        .json(json!({ "state": "approved" }))
        .await
        .assert_status(422);

    let mut archived = Repository::first_where(Repository::id.eq(repository.id))
        .await?
        .expect("the repository exists");
    let archived_at: laravel::time::Timestamp = laravel::now().into();
    laravel::model::update!(archived {
        archived_at: Some(archived_at)
    })
    .await?;
    app.post(&reviews_url)
        .acting_as(&reviewer)
        .json(json!({ "state": "approved" }))
        .await
        .assert_forbidden();

    app.post(&reviews_url)
        .form([("state", "approved")])
        .await
        .assert_redirect_contains("/login");

    Ok(())
}

#[laravel::test]
async fn protected_branches_require_approvals_before_merging(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let reviewer = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let base = head(&repository, "main")?.unwrap();
    commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    let pull = open_pull(&app, &author, &repository).await?;
    let url = format!("/{}/forge/pulls/1", owner.username);
    let settings = format!("/{}/forge/settings/branches", owner.username);

    app.post(settings)
        .acting_as(&owner)
        .form([("pattern", "main"), ("required_approvals", "1")])
        .await
        .assert_redirect();

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("required_approvals", 1)
        .equals("approvals", 0)
        .equals("can_merge", false);

    app.post(format!("{url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);
    assert_eq!(head(&repository, "main")?, Some(base));

    app.post(format!("{url}/reviews"))
        .acting_as(&reviewer)
        .json(json!({ "state": "approved" }))
        .await
        .assert_redirect_to(&url);

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("approvals", 1)
        .equals("can_merge", true);

    app.post(format!("{url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect_to(&url);
    let merged = PullRequest::first_where(PullRequest::id.eq(pull.id))
        .await?
        .expect("the pull request exists");
    assert_eq!(merged.state, PullRequestState::Merged);

    Ok(())
}

#[laravel::test]
async fn admin_only_protection_limits_merges_to_administrators(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    let pull = open_pull(&app, &author, &repository).await?;
    let url = format!("/{}/forge/pulls/1", owner.username);

    app.post(format!("/{}/forge/settings/branches", owner.username))
        .acting_as(&owner)
        .form([("pattern", "main"), ("restrict_pushes", "true")])
        .await
        .assert_redirect();

    app.get(&url)
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("restricted_merge", true)
        .equals("can_merge", false);

    app.post(format!("{url}/merge"))
        .acting_as(&author)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);
    assert!(
        PullRequest::first_where(PullRequest::id.eq(pull.id))
            .await?
            .expect("the pull request exists")
            .is_open()
    );

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("restricted_merge", false)
        .equals("can_merge", true);

    app.post(format!("{url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect_to(&url);

    Ok(())
}

#[laravel::test]
async fn branch_protection_settings_are_admin_only_and_validated(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    let settings = format!("/{}/forge/settings/branches", owner.username);

    app.get(&settings).acting_as(&other).await.assert_forbidden();
    app.post(&settings)
        .acting_as(&other)
        .json(json!({ "pattern": "main" }))
        .await
        .assert_forbidden();

    app.get(&settings)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Repositories/ProtectedBranches")
        .has_count("protections", 0);

    app.post(&settings)
        .acting_as(&owner)
        .from(&settings)
        .form([("pattern", "bad branch")])
        .await
        .assert_redirect_back_with_errors(&["pattern"]);
    app.post(&settings)
        .acting_as(&owner)
        .from(&settings)
        .form([("pattern", "main"), ("required_approvals", "11")])
        .await
        .assert_redirect_back_with_errors(&["required_approvals"]);
    app.post(&settings)
        .acting_as(&owner)
        .form([
            ("pattern", "release/*"),
            ("required_approvals", "2"),
            ("restrict_pushes", "true"),
        ])
        .await
        .assert_redirect();
    app.post(&settings)
        .acting_as(&owner)
        .from(&settings)
        .form([("pattern", "release/*")])
        .await
        .assert_redirect_back_with_errors(&["pattern"]);

    let row = BranchProtection::first_where(BranchProtection::repository_id.eq(repository.id))
        .await?
        .expect("the protection exists");
    assert_eq!(row.pattern, "release/*");
    assert_eq!(row.required_approvals, 2);
    assert!(row.restrict_pushes);
    assert!(!row.allow_deletions);
    assert!(row.applies("release/1.0"));
    assert!(!row.applies("main"));

    app.patch(format!("{settings}/{}", row.id))
        .acting_as(&owner)
        .json(json!({
            "pattern": "release/*",
            "required_approvals": 0,
            "restrict_pushes": false,
            "allow_deletions": true,
        }))
        .await
        .assert_redirect();
    let row = BranchProtection::first_where(BranchProtection::id.eq(row.id))
        .await?
        .expect("the protection exists");
    assert_eq!(row.required_approvals, 0);
    assert!(!row.restrict_pushes);
    assert!(row.allow_deletions);

    app.delete(format!("{settings}/{}", row.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert!(
        BranchProtection::first_where(BranchProtection::repository_id.eq(repository.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn pull_request_events_notify_the_author_and_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let author = User::factory().create().await?;
    let reviewer = User::factory().create().await?;
    let repository = seeded_repository(&owner).await?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(head(&repository, "main")?.unwrap()),
        &[("README.md", "feature\n")],
        "Feature",
    )?;
    let _pull = open_pull(&app, &author, &repository).await?;
    let url = format!("/{}/forge/pulls/1", owner.username);

    let kinds = |rows: Vec<Notification>, user: &User| -> Vec<NotificationKind> {
        rows.into_iter()
            .filter(|row| row.user_id == user.id)
            .map(|row| row.kind)
            .collect()
    };

    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert_eq!(kinds(rows, &owner), vec![NotificationKind::PullRequestOpened]);
    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert!(kinds(rows, &author).is_empty());

    app.post(format!("{url}/reviews"))
        .acting_as(&reviewer)
        .json(json!({ "state": "approved" }))
        .await
        .assert_redirect_to(&url);
    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert_eq!(kinds(rows, &author), vec![NotificationKind::PullRequestReviewed]);

    app.post(format!("{url}/merge"))
        .acting_as(&owner)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect_to(&url);
    let rows = Notification::query().order_by(Notification::id).get().await?;
    assert_eq!(
        kinds(rows, &author),
        vec![
            NotificationKind::PullRequestReviewed,
            NotificationKind::PullRequestMerged
        ]
    );

    Ok(())
}
