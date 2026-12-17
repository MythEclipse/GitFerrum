use std::time::{SystemTime, UNIX_EPOCH};

use laravel::console::{Console, command};
use laravel::model::create;

use crate::git::{blocking, storage, workflows};
use crate::models::{Repository, WorkflowJob, WorkflowRun, WorkflowStatus};

/// Start every scheduled workflow whose cron expression matches the current UTC minute. At most
/// one run per repository, workflow and minute is created, so running the command twice in the
/// same minute does not duplicate runs. Intended to run every minute from the scheduler.
#[command("workflows:run-due")]
async fn workflows_run_due(console: &mut Console) -> laravel::Result<u8> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0);
    let minute_start = laravel::time::Timestamp::from_second(now - now.rem_euclid(60)).ok();
    let mut started = 0;
    for repository in Repository::query().order_by(Repository::id).get().await? {
        if repository.is_archived() {
            continue;
        }
        let (root, owner_id, repository_id, default_branch) = (
            storage::root(),
            repository.owner_id,
            repository.id,
            repository.default_branch.clone(),
        );
        let definitions =
            blocking(move || workflows::definitions(&root, owner_id, repository_id, &default_branch)).await?;
        let due: Vec<workflows::WorkflowDefinition> = definitions
            .into_iter()
            .filter(|definition| {
                definition.events.iter().any(|event| event == "schedule")
                    && definition
                        .schedule
                        .as_deref()
                        .is_some_and(|expression| crate::cron::matches(expression, now))
            })
            .collect();
        if due.is_empty() {
            continue;
        }
        let (root, owner_id, repository_id, default_branch) = (
            storage::root(),
            repository.owner_id,
            repository.id,
            repository.default_branch.clone(),
        );
        let sha = blocking(move || {
            let repo = crate::git::engine::open(&root, owner_id, repository_id)?;
            Ok(
                crate::git::engine::resolve_commit(&repo, &format!("refs/heads/{default_branch}"))?
                    .map(|id| id.to_string()),
            )
        })
        .await?;
        let Some(sha) = sha else {
            continue;
        };
        for definition in due {
            let already_started = WorkflowRun::query()
                .filter(
                    WorkflowRun::repository_id.eq(repository.id)
                        & WorkflowRun::workflow_name.eq(&definition.name)
                        & WorkflowRun::event.eq("schedule"),
                )
                .order_by(WorkflowRun::id.desc())
                .first()
                .await?
                .is_some_and(|run| minute_start.is_some_and(|start| run.created_at >= start));
            if already_started {
                continue;
            }
            let run = create!(WorkflowRun {
                repository: &repository,
                workflow_name: definition.name.as_str(),
                workflow_path: definition.path.as_str(),
                event: "schedule",
                reference: repository.default_branch.as_str(),
                sha: sha.as_str(),
                status: WorkflowStatus::Queued,
                created_by_id: None,
            })
            .await?;
            for job in &definition.jobs {
                create!(WorkflowJob {
                    workflow_run: &run,
                    name: job.as_str(),
                    command: definition.commands.get(job).cloned().unwrap_or_default(),
                    status: WorkflowStatus::Queued,
                    runner_id: None,
                    started_at: None,
                    completed_at: None,
                })
                .await?;
            }
            started += 1;
            console.line(format!(
                "started {} on {}@{} (#{})",
                definition.name, repository.name, repository.default_branch, run.id
            ));
        }
    }
    console.info(format!("Started {started} scheduled workflow runs."));

    Ok(0)
}
