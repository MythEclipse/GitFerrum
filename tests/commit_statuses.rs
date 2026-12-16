use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{PersonalAccessToken, PullRequest, PullRequestState, Repository, User, Visibility};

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
    let previous = match repo.try_find_reference(reference)? {
        Some(existing) => gix::refs::transaction::PreviousValue::MustExistAndMatch(existing.id().detach().into()),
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

fn head(repository: &Repository, branch: &str) -> laravel::Result<ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    engine::resolve_commit(&repo, &format!("refs/heads/{branch}"))?
        .ok_or_else(|| laravel::Error::from(std::io::Error::other("the branch has no commit")))
}

async fn seeded_repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    commit(
        &repository,
        "refs/heads/main",
        None,
        &[("README.md", "base\n")],
        "Initial commit",
    )?;

    Ok(repository)
}

async fn token_for(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "ci",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

#[laravel::test]
async fn the_statuses_api_reports_and_combines_commit_statuses(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = seeded_repository(&alice, "forge", Visibility::Public).await?;
    let sha = head(&repository, "main")?.to_string();
    let alice_token = token_for(&alice).await?;
    let bob_token = token_for(&bob).await?;
    let post = format!("/api/repositories/{}/forge/statuses/{sha}", alice.username);

    // Tokens with write access are required to report statuses.
    app.post(&post)
        .json(json!({ "context": "ci/build", "state": "success" }))
        .await
        .assert_unauthorized();
    app.post(&post)
        .header("authorization", format!("Bearer {bob_token}"))
        .json(json!({ "context": "ci/build", "state": "success" }))
        .await
        .assert_forbidden();
    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/build", "state": "bogus" }))
        .await
        .assert_status(422);
    let short = format!("/api/repositories/{}/forge/statuses/abc", alice.username);
    app.post(&short)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/build", "state": "success" }))
        .await
        .assert_status(422);
    let missing = format!("/api/repositories/{}/forge/statuses/{}", alice.username, "0".repeat(40));
    app.post(&missing)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/build", "state": "success" }))
        .await
        .assert_status(422);

    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/build", "state": "pending", "description": "running" }))
        .await
        .assert_ok()
        .assert_json(json!({ "context": "ci/build", "state": "pending", "description": "running" }));

    // Anybody who can read the repository sees the combined state.
    let list = format!("/api/repositories/{}/forge/commits/{sha}/statuses", alice.username);
    app.get(&list)
        .await
        .assert_ok()
        .assert_json(json!({ "state": "pending" }))
        .assert_json(json!({ "statuses": [{ "context": "ci/build", "state": "pending" }] }));

    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/test", "state": "success" }))
        .await
        .assert_ok();
    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/build", "state": "success" }))
        .await
        .assert_ok();
    app.get(&list)
        .await
        .assert_ok()
        .assert_json(json!({ "state": "success" }))
        .assert_json(json!({ "statuses": [
            { "context": "ci/build", "state": "success" },
            { "context": "ci/test", "state": "success" }
        ] }));

    // A failing context makes the combined state fail; a new report for the same context
    // replaces the old one instead of adding another entry.
    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/test", "state": "failure", "target_url": "https://ci.example/1" }))
        .await
        .assert_ok();
    app.get(&list)
        .await
        .assert_ok()
        .assert_json(json!({ "state": "failure" }));
    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/test", "state": "success" }))
        .await
        .assert_ok();
    app.get("/api/repositories/{owner}/forge/commits/{sha}/statuses")
        .await
        .assert_not_found();

    // Private repositories hide their statuses from anonymous callers.
    let private = seeded_repository(&alice, "secret", Visibility::Private).await?;
    let private_sha = head(&private, "main")?.to_string();
    let private_list = format!(
        "/api/repositories/{}/secret/commits/{private_sha}/statuses",
        alice.username
    );
    app.get(&private_list).await.assert_not_found();
    app.get(&private_list)
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn required_status_checks_block_merges_until_they_pass(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = seeded_repository(&alice, "forge", Visibility::Public).await?;
    let base = head(&repository, "main")?;
    commit(
        &repository,
        "refs/heads/feature",
        Some(base),
        &[("README.md", "feature\n")],
        "Document the feature",
    )?;
    app.post(format!("/{}/forge/pulls", alice.username))
        .acting_as(&bob)
        .form([
            ("title", "Add a feature"),
            ("body", ""),
            ("source_branch", "feature"),
            ("target_branch", "main"),
        ])
        .await
        .assert_redirect();
    let alice_token = token_for(&alice).await?;

    // Protection with two required checks; an empty checks field also parses.
    app.post(format!("/{}/forge/settings/branches", alice.username))
        .acting_as(&alice)
        .form([
            ("pattern", "main"),
            ("required_approvals", "0"),
            ("required_checks", "ci/build, ci/test"),
        ])
        .await
        .assert_redirect();
    let page = app
        .get(format!("/{}/forge/settings/branches", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia();
    page.has_count("protections.0.required_checks", 2)
        .equals("protections.0.required_checks.0", "ci/build")
        .equals("protections.0.required_checks.1", "ci/test");

    // Before any status is reported the pull request waits on both checks.
    let page = app
        .get(format!("/{}/forge/pulls/1", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia();
    page.has_count("required_checks", 2)
        .has_count("failing_checks", 2)
        .equals("can_merge", false)
        .equals("commit_status.state", "pending");
    app.post(format!("/{}/forge/pulls/1/merge", alice.username))
        .acting_as(&alice)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);

    // One check passing still leaves the merge blocked on the other.
    let feature_sha = head(&repository, "feature")?.to_string();
    let post = format!("/api/repositories/{}/forge/statuses/{feature_sha}", alice.username);
    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/build", "state": "success" }))
        .await
        .assert_ok();
    app.get(format!("/{}/forge/pulls/1", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("failing_checks", 1)
        .equals("failing_checks.0", "ci/test")
        .equals("can_merge", false);
    app.post(format!("/{}/forge/pulls/1/merge", alice.username))
        .acting_as(&alice)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_status(422);

    // Both checks passing unblocks the merge.
    app.post(&post)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "context": "ci/test", "state": "success" }))
        .await
        .assert_ok();
    app.get(format!("/{}/forge/pulls/1", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("failing_checks", 0)
        .equals("can_merge", true)
        .equals("commit_status.state", "success")
        .has_count("commit_status.statuses", 2);
    app.post(format!("/{}/forge/pulls/1/merge", alice.username))
        .acting_as(&alice)
        .json(json!({ "strategy": "merge" }))
        .await
        .assert_redirect();
    let pull = PullRequest::query()
        .filter(PullRequest::repository_id.eq(repository.id))
        .order_by(PullRequest::id.desc())
        .first()
        .await?
        .expect("the pull request exists");
    assert_eq!(pull.state, PullRequestState::Merged);

    Ok(())
}
