use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{
    CommitState, CommitStatus, PersonalAccessToken, Repository, Runner, User, Visibility, WorkflowJob, WorkflowRun,
    WorkflowStatus,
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

fn write_tree(
    repo: &gix::Repository,
    entries: Vec<(&str, gix::objs::tree::EntryKind, ObjectId)>,
) -> laravel::Result<ObjectId> {
    let mut entries: Vec<gix::objs::tree::Entry> = entries
        .into_iter()
        .map(|(name, kind, oid)| gix::objs::tree::Entry {
            mode: kind.into(),
            filename: gix::bstr::BString::from(name),
            oid,
        })
        .collect();
    entries.sort_by(|left, right| left.filename.cmp(&right.filename));

    Ok(repo.write_object(&gix::objs::Tree { entries })?.detach())
}

/// Seeds a repository whose main branch holds `.gitferrum/workflows/ci.json` plus a README.
async fn seeded_repository(owner: &User) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let readme = repo.write_blob(b"hello\n")?.detach();
    let workflow = repo
        .write_blob(br#"{"name": "CI", "jobs": ["build", "test"]}"#)?
        .detach();
    let workflows = write_tree(&repo, vec![("ci.json", gix::objs::tree::EntryKind::Blob, workflow)])?;
    let gitferrum = write_tree(&repo, vec![("workflows", gix::objs::tree::EntryKind::Tree, workflows)])?;
    let root = write_tree(
        &repo,
        vec![
            ("README.md", gix::objs::tree::EntryKind::Blob, readme),
            (".gitferrum", gix::objs::tree::EntryKind::Tree, gitferrum),
        ],
    )?;
    let id = repo
        .write_object(&gix::objs::Commit {
            tree: root,
            parents: Vec::new().into(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: "Initial commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let name = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        name,
        id,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "seed",
    ))?;

    Ok(repository)
}

async fn user_token(user: &User) -> laravel::Result<String> {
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
async fn workflows_run_through_registered_runners(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = seeded_repository(&alice).await?;
    let alice_token = user_token(&alice).await?;
    let base = format!("/{}/forge", alice.username);

    // Definitions appear on the Actions page.
    app.get(format!("{base}/actions"))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .component("Repositories/Actions")
        .has_count("definitions", 1)
        .equals("definitions.0.name", "CI")
        .has_count("definitions.0.jobs", 2);

    // Starting a run needs write access and a known workflow and branch.
    app.post(format!("{base}/actions/runs"))
        .acting_as(&bob)
        .form([("workflow", "CI"), ("reference", "")])
        .await
        .assert_forbidden();
    app.post(format!("{base}/actions/runs"))
        .acting_as(&alice)
        .form([("workflow", "nope"), ("reference", "")])
        .await
        .assert_redirect();
    app.post(format!("{base}/actions/runs"))
        .acting_as(&alice)
        .form([("workflow", "CI"), ("reference", "no-such-branch")])
        .await
        .assert_redirect();
    assert!(
        WorkflowRun::query()
            .filter(WorkflowRun::repository_id.eq(repository.id))
            .count()
            .await?
            == 0
    );
    app.post(format!("{base}/actions/runs"))
        .acting_as(&alice)
        .form([("workflow", "ci"), ("reference", "")])
        .await
        .assert_redirect();
    let run = WorkflowRun::query()
        .filter(WorkflowRun::repository_id.eq(repository.id))
        .order_by(WorkflowRun::id.desc())
        .first()
        .await?
        .expect("the run exists");
    assert_eq!(run.workflow_name, "CI");
    assert_eq!(run.workflow_path, ".gitferrum/workflows/ci.json");
    assert_eq!(run.event, "manual");
    assert_eq!(run.reference, "main");
    assert_eq!(run.status, WorkflowStatus::Queued);
    assert_eq!(run.sha.len(), 40);
    let jobs = WorkflowJob::query()
        .filter(WorkflowJob::workflow_run_id.eq(run.id))
        .order_by(WorkflowJob::id)
        .get()
        .await?;
    assert_eq!(
        jobs.iter().map(|job| job.name.as_str()).collect::<Vec<_>>(),
        vec!["build", "test"]
    );
    assert!(jobs.iter().all(|job| job.status == WorkflowStatus::Queued));

    // Registering a runner needs a write token; the token is returned once.
    let runners_url = format!("/api/repositories/{}/forge/runners", alice.username);
    let registered = app
        .post(&runners_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "name": "laptop" }))
        .await;
    registered.assert_ok().assert_json(json!({ "name": "laptop" }));
    let runner_plaintext = registered.json()["token"]
        .as_str()
        .expect("the token is shown once")
        .to_owned();
    let runner = Runner::first_where(Runner::repository_id.eq(repository.id))
        .await?
        .expect("the runner is registered");
    app.post(&runners_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "name": "laptop" }))
        .await
        .assert_status(422);
    assert_eq!(runner.repository_id, repository.id);

    // Runner calls need the runner token (user tokens are not runner tokens).
    app.post("/api/runner/jobs/claim").await.assert_unauthorized();
    app.post("/api/runner/jobs/claim")
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_unauthorized();

    // Claiming hands out the jobs in order and marks the run in progress.
    let first = app
        .post("/api/runner/jobs/claim")
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .await;
    first.assert_ok().assert_json(json!({
        "job": { "name": "build", "workflow_name": "CI", "ref": "main", "sha": run.sha.clone() }
    }));
    let build_job = first.json()["job"]["id"].as_u64().expect("job id");
    let second = app
        .post("/api/runner/jobs/claim")
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .await;
    let test_job = second.json()["job"]["id"].as_u64().expect("job id");
    second.assert_ok().assert_json(json!({ "job": { "name": "test" } }));
    app.post("/api/runner/jobs/claim")
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .await
        .assert_status(204);
    let reloaded = WorkflowRun::first_where(WorkflowRun::id.eq(run.id))
        .await?
        .expect("run");
    assert_eq!(reloaded.status, WorkflowStatus::InProgress);

    // Logs are accepted from the runner that owns the running job.
    app.post(format!("/api/runner/jobs/{build_job}/logs"))
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .body(b"compiling...\n".to_vec())
        .await
        .assert_ok()
        .assert_json(json!({ "appended": 13 }));
    app.post(format!("/api/runner/jobs/{build_job}/logs"))
        .body(b"anonymous".to_vec())
        .await
        .assert_unauthorized();

    // Completing the first job leaves the run in progress; failing the second fails the run and
    // reports the workflow as a failing commit status.
    app.post(format!("/api/runner/jobs/{build_job}/complete"))
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .json(json!({ "result": "success" }))
        .await
        .assert_ok();
    let reloaded = WorkflowRun::first_where(WorkflowRun::id.eq(run.id))
        .await?
        .expect("run");
    assert_eq!(reloaded.status, WorkflowStatus::InProgress);
    app.post(format!("/api/runner/jobs/{test_job}/complete"))
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .json(json!({ "result": "bogus" }))
        .await
        .assert_status(422);
    app.post(format!("/api/runner/jobs/{test_job}/complete"))
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .json(json!({ "result": "failure" }))
        .await
        .assert_ok();
    let reloaded = WorkflowRun::first_where(WorkflowRun::id.eq(run.id))
        .await?
        .expect("run");
    assert_eq!(reloaded.status, WorkflowStatus::Failure);
    let status = CommitStatus::query()
        .filter(CommitStatus::repository_id.eq(repository.id) & CommitStatus::sha.eq(&run.sha))
        .first()
        .await?
        .expect("the workflow recorded a commit status");
    assert_eq!(status.context, "CI");
    assert_eq!(status.state, CommitState::Failure);

    // The run page shows the job logs.
    app.get(format!("{base}/actions/runs/{}", run.id))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .component("Repositories/ActionRun")
        .equals("run.status", "failure")
        .equals("logs.0.content", "compiling...\n");

    // A second all-green run shares the "CI" context and flips it to success.
    app.post(format!("{base}/actions/runs"))
        .acting_as(&alice)
        .form([("workflow", "CI"), ("reference", "")])
        .await
        .assert_redirect();
    for _ in 0..2 {
        let response = app
            .post("/api/runner/jobs/claim")
            .header("authorization", format!("Bearer {runner_plaintext}"))
            .await;
        let job = response.json()["job"]["id"].as_u64().expect("job id");
        app.post(format!("/api/runner/jobs/{job}/complete"))
            .header("authorization", format!("Bearer {runner_plaintext}"))
            .json(json!({ "result": "success" }))
            .await
            .assert_ok();
    }
    let latest = WorkflowRun::query()
        .filter(WorkflowRun::repository_id.eq(repository.id))
        .order_by(WorkflowRun::id.desc())
        .first()
        .await?
        .expect("second run");
    assert_eq!(latest.status, WorkflowStatus::Success);
    let status = CommitStatus::query()
        .filter(
            CommitStatus::repository_id.eq(repository.id)
                & CommitStatus::sha.eq(&latest.sha)
                & CommitStatus::context.eq("CI"),
        )
        .first()
        .await?
        .expect("status");
    assert_eq!(status.state, CommitState::Success);

    // Cancelling marks the run and queued jobs cancelled; nothing is left to claim.
    app.post(format!("{base}/actions/runs"))
        .acting_as(&alice)
        .form([("workflow", "CI"), ("reference", "")])
        .await
        .assert_redirect();
    let third = WorkflowRun::query()
        .filter(WorkflowRun::repository_id.eq(repository.id))
        .order_by(WorkflowRun::id.desc())
        .first()
        .await?
        .expect("third run");
    app.post(format!("{base}/actions/runs/{}/cancel", third.id))
        .acting_as(&bob)
        .await
        .assert_forbidden();
    app.post(format!("{base}/actions/runs/{}/cancel", third.id))
        .acting_as(&alice)
        .await
        .assert_redirect();
    let third = WorkflowRun::first_where(WorkflowRun::id.eq(third.id))
        .await?
        .expect("third run");
    assert_eq!(third.status, WorkflowStatus::Cancelled);
    assert!(
        WorkflowJob::query()
            .filter(WorkflowJob::workflow_run_id.eq(third.id) & WorkflowJob::status.eq(WorkflowStatus::Queued))
            .count()
            .await?
            == 0
    );
    app.post("/api/runner/jobs/claim")
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .await
        .assert_status(204);

    // Revoking a runner invalidates its token.
    let revoke_url = format!("{}/{}", runners_url, runner.id);
    app.delete(&revoke_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok();
    app.post("/api/runner/jobs/claim")
        .header("authorization", format!("Bearer {runner_plaintext}"))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn external_api_dispatches_a_manual_workflow(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = seeded_repository(&alice).await?;
    let alice_token = user_token(&alice).await?;
    let bob_token = user_token(&bob).await?;
    let base = format!(
        "/api/repositories/{}/{}/actions/workflows",
        alice.username, repository.name
    );

    // Unauthenticated and unrelated tokens are refused.
    app.post(format!("{base}/ci/dispatches"))
        .json(json!({ "ref": "main" }))
        .await
        .assert_unauthorized();
    app.post(format!("{base}/ci/dispatches"))
        .header("authorization", format!("Bearer {bob_token}"))
        .json(json!({ "ref": "main" }))
        .await
        .assert_forbidden();
    app.post(format!("{base}/nope/dispatches"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "ref": "main" }))
        .await
        .assert_not_found();
    app.post(format!("{base}/ci/dispatches"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "ref": "missing-branch" }))
        .await
        .assert_invalid(&["reference"]);

    // A write token dispatches by file stem (case-insensitive), defaulting to the default branch.
    app.post(format!("{base}/CI.json/dispatches"))
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({}))
        .await
        .assert_status(201);
    let run = WorkflowRun::query()
        .filter(WorkflowRun::repository_id.eq(repository.id))
        .order_by(WorkflowRun::id.desc())
        .first()
        .await?
        .expect("the run exists");
    assert_eq!(run.workflow_name, "CI");
    assert_eq!(run.event, "manual");
    assert_eq!(run.reference, "main");
    assert_eq!(run.created_by_id, Some(alice.id));
    assert_eq!(
        WorkflowJob::query()
            .filter(WorkflowJob::workflow_run_id.eq(run.id))
            .count()
            .await?,
        2
    );

    Ok(())
}
