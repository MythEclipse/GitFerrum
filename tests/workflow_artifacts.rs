use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::{engine, storage};
use app::models::{PersonalAccessToken, Repository, User, Visibility, WorkflowArtifact, WorkflowRun};
use app::packages as store;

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

async fn seeded_repository(owner: &User) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let workflow = repo.write_blob(br#"{"name": "CI", "jobs": ["build"]}"#)?.detach();
    let workflows = write_tree(&repo, vec![("ci.json", gix::objs::tree::EntryKind::Blob, workflow)])?;
    let gitferrum = write_tree(&repo, vec![("workflows", gix::objs::tree::EntryKind::Tree, workflows)])?;
    let root = write_tree(&repo, vec![(".gitferrum", gix::objs::tree::EntryKind::Tree, gitferrum)])?;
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
        name: "artifacts",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

#[laravel::test]
async fn runners_upload_artifacts_and_readers_download_them(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let repository = seeded_repository(&alice).await?;
    let alice_token = user_token(&alice).await?;
    let bob_token = user_token(&bob).await?;
    let base = format!("/{}/forge", alice.username);
    let runners_url = format!("/api/repositories/{}/forge/runners", alice.username);

    let registered = app
        .post(&runners_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "name": "laptop" }))
        .await;
    let runner_token = registered.json()["token"].as_str().expect("runner token").to_owned();
    let other = app
        .post(&runners_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .json(json!({ "name": "other" }))
        .await;
    let other_token = other.json()["token"].as_str().expect("runner token").to_owned();

    app.post(format!("{base}/actions/runs"))
        .acting_as(&alice)
        .form([("workflow", "CI"), ("reference", "")])
        .await
        .assert_redirect();
    let run = WorkflowRun::query()
        .filter(WorkflowRun::repository_id.eq(repository.id))
        .order_by(WorkflowRun::id.desc())
        .first()
        .await?
        .expect("the run exists");
    let claimed = app
        .post("/api/runner/jobs/claim")
        .header("authorization", format!("Bearer {runner_token}"))
        .await;
    let job = claimed.json()["job"]["id"].as_u64().expect("job id");
    let artifacts_url = format!(
        "/api/repositories/{}/forge/actions/runs/{}/artifacts",
        alice.username, run.id
    );

    // Uploads need the runner token of the runner that claimed a running job.
    let upload_url = format!("/api/runner/jobs/{job}/artifacts/dist?filename=app.tar.gz");
    app.post(format!("/api/runner/jobs/{job}/artifacts/dist"))
        .body(b"binarydata".to_vec())
        .await
        .assert_unauthorized();
    app.post(format!("/api/runner/jobs/{job}/artifacts/dist"))
        .header("authorization", format!("Bearer {alice_token}"))
        .body(b"binarydata".to_vec())
        .await
        .assert_unauthorized();
    app.post(format!("/api/runner/jobs/{job}/artifacts/dist"))
        .header("authorization", format!("Bearer {other_token}"))
        .body(b"binarydata".to_vec())
        .await
        .assert_not_found();
    app.post(format!("/api/runner/jobs/{job}/artifacts/.bad"))
        .header("authorization", format!("Bearer {runner_token}"))
        .body(b"binarydata".to_vec())
        .await
        .assert_status(422);
    app.post(format!("/api/runner/jobs/{job}/artifacts/dist?filename=bad/name.bin"))
        .header("authorization", format!("Bearer {runner_token}"))
        .body(b"binarydata".to_vec())
        .await
        .assert_status(422);
    app.post(format!("/api/runner/jobs/{job}/artifacts/dist"))
        .header("authorization", format!("Bearer {runner_token}"))
        .body(Vec::new())
        .await
        .assert_status(422);

    app.post(&upload_url)
        .header("authorization", format!("Bearer {runner_token}"))
        .body(b"binarydata".to_vec())
        .await
        .assert_ok()
        .assert_json(json!({
            "name": "dist",
            "filename": "app.tar.gz",
            "size_bytes": 10,
            "sha256": store::digest(b"binarydata"),
        }));

    // Readers list and download; the stored filename is used for the download header.
    app.get(&artifacts_url)
        .await
        .assert_ok()
        .assert_json(json!({ "artifacts": [
            { "name": "dist", "filename": "app.tar.gz", "size_bytes": 10, "sha256": store::digest(b"binarydata") }
        ] }));
    let download_url = format!("{artifacts_url}/dist");
    app.get(&download_url)
        .await
        .assert_ok()
        .assert_header("content-disposition", "attachment; filename=\"app.tar.gz\"");
    assert_eq!(app.get(&download_url).await.text(), "binarydata");

    // A second upload with the same name replaces the artifact.
    app.post(format!("/api/runner/jobs/{job}/artifacts/dist?filename=app-2.bin"))
        .header("authorization", format!("Bearer {runner_token}"))
        .body(b"newer payload".to_vec())
        .await
        .assert_ok();
    assert_eq!(app.get(&download_url).await.text(), "newer payload");
    app.get(&artifacts_url)
        .await
        .assert_ok()
        .assert_json(json!({ "artifacts": [{ "name": "dist", "filename": "app-2.bin", "size_bytes": 13 }] }));
    assert_eq!(
        WorkflowArtifact::query()
            .filter(WorkflowArtifact::workflow_run_id.eq(run.id))
            .count()
            .await?,
        1
    );

    // The run page lists the artifacts.
    app.get(format!("{base}/actions/runs/{}", run.id))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("artifacts", 1)
        .equals("artifacts.0.name", "dist")
        .equals("artifacts.0.filename", "app-2.bin");

    // Once the job finished, no more artifacts are accepted for it.
    app.post(format!("/api/runner/jobs/{job}/complete"))
        .header("authorization", format!("Bearer {runner_token}"))
        .json(json!({ "result": "success" }))
        .await
        .assert_ok();
    app.post(format!("/api/runner/jobs/{job}/artifacts/late"))
        .header("authorization", format!("Bearer {runner_token}"))
        .body(b"late".to_vec())
        .await
        .assert_status(409);

    // Deleting an artifact needs write access and removes its bytes.
    app.delete(&download_url).await.assert_unauthorized();
    app.delete(&download_url)
        .header("authorization", format!("Bearer {bob_token}"))
        .await
        .assert_forbidden();
    app.delete(&download_url)
        .header("authorization", format!("Bearer {alice_token}"))
        .await
        .assert_ok()
        .assert_json(json!({ "deleted": true, "name": "dist" }));
    app.get(&download_url).await.assert_not_found();
    app.get(&artifacts_url)
        .await
        .assert_ok()
        .assert_json(json!({ "artifacts": [] }));

    Ok(())
}
