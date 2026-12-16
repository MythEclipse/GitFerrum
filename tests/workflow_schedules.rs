use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{Repository, User, Visibility, WorkflowJob, WorkflowRun, WorkflowStatus};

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

/// Seeds a repository whose main branch holds scheduled workflow definitions.
async fn seeded_repository(owner: &User, name: &str) -> laravel::Result<(Repository, ObjectId)> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let nightly = repo
        .write_blob(br#"{"name": "Nightly", "jobs": ["build"], "on": ["schedule"], "schedule": "* * * * *"}"#)?
        .detach();
    let never = repo
        .write_blob(br#"{"name": "Never", "jobs": ["other"], "on": ["schedule"], "schedule": "0 0 31 2 *"}"#)?
        .detach();
    let unscheduled = repo
        .write_blob(br#"{"name": "Unscheduled", "jobs": ["other"], "on": ["schedule"]}"#)?
        .detach();
    let workflows = write_tree(
        &repo,
        vec![
            ("nightly.json", gix::objs::tree::EntryKind::Blob, nightly),
            ("never.json", gix::objs::tree::EntryKind::Blob, never),
            ("unscheduled.json", gix::objs::tree::EntryKind::Blob, unscheduled),
        ],
    )?;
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
    let full = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        full,
        id,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "seed",
    ))?;

    Ok((repository, id))
}

#[laravel::test]
async fn workflows_run_due_starts_only_matching_scheduled_workflows_once_per_minute(
    app: Application,
) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let (repository, main) = seeded_repository(&alice, "forge").await?;
    let (archived, _) = seeded_repository(&alice, "old").await?;
    let mut archived = archived;
    laravel::model::update!(archived {
        archived_at: Some(laravel::now())
    })
    .await?;

    app.command("workflows:run-due")
        .await
        .assert_successful()
        .assert_output_contains("started Nightly on forge@main")
        .assert_error_output_contains("Started 1 scheduled workflow runs.");

    let runs = WorkflowRun::query()
        .filter(WorkflowRun::repository_id.eq(repository.id))
        .get()
        .await?;
    assert_eq!(runs.len(), 1, "only the every-minute workflow matches");
    let run = &runs[0];
    assert_eq!(run.workflow_name, "Nightly");
    assert_eq!(run.workflow_path, ".gitferrum/workflows/nightly.json");
    assert_eq!(run.event, "schedule");
    assert_eq!(run.reference, "main");
    assert_eq!(run.sha, main.to_string());
    assert_eq!(run.status, WorkflowStatus::Queued);
    assert_eq!(run.created_by_id, None);
    let jobs = WorkflowJob::query()
        .filter(WorkflowJob::workflow_run_id.eq(run.id))
        .get()
        .await?;
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].name, "build");
    assert_eq!(jobs[0].status, WorkflowStatus::Queued);

    // Running again in the same minute creates nothing new; the archived repository is skipped.
    app.command("workflows:run-due")
        .await
        .assert_successful()
        .assert_error_output_contains("Started 0 scheduled workflow runs.");
    assert_eq!(
        WorkflowRun::query()
            .filter(WorkflowRun::repository_id.eq(repository.id))
            .count()
            .await?,
        1
    );
    assert_eq!(
        WorkflowRun::query()
            .filter(WorkflowRun::repository_id.eq(archived.id))
            .count()
            .await?,
        0
    );

    Ok(())
}
