use laravel::auth::Auth;
use laravel::http::{Response, StatusCode, header};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::audit;
use crate::git::{blocking, storage, workflows};
use crate::http::handlers::access::Access;
use crate::http::handlers::api::{authenticate, forbidden, not_found, unauthenticated, visible_repository};
use crate::http::handlers::profiles::Profile;
use crate::models::{
    CommitState, Repository, Runner, User, WorkflowArtifact, WorkflowJob, WorkflowJobLog, WorkflowRun, WorkflowStatus,
};
use crate::packages as store;
use crate::statuses;

#[derive(Serialize)]
pub struct JobView {
    pub id: u64,
    pub name: String,
    pub status: WorkflowStatus,
    pub status_label: &'static str,
    pub runner: Option<String>,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct RunView {
    pub id: u64,
    pub workflow_name: String,
    pub workflow_path: String,
    pub event: String,
    pub reference: String,
    pub sha: String,
    pub status: WorkflowStatus,
    pub status_label: &'static str,
    pub actor: Option<String>,
    pub created_at: Timestamp,
    pub jobs: Vec<JobView>,
}

#[derive(Serialize)]
pub struct RunnerView {
    pub id: u64,
    pub name: String,
    pub token_prefix: String,
    pub last_seen_at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct DefinitionView {
    pub path: String,
    pub name: String,
    pub jobs: Vec<String>,
    pub events: Vec<String>,
    pub schedule: Option<String>,
}

async fn runs_for(repository_id: &u64) -> laravel::Result<Vec<RunView>> {
    let mut runs = Vec::new();
    for run in WorkflowRun::query()
        .filter(WorkflowRun::repository_id.eq(repository_id))
        .with(WorkflowRun::created_by)
        .order_by(WorkflowRun::id.desc())
        .limit(30)
        .get()
        .await?
    {
        let actor = run
            .created_by
            .try_loaded()
            .and_then(|user| user.as_ref().map(|user| user.username.clone()));
        let mut jobs = Vec::new();
        for job in WorkflowJob::query()
            .filter(WorkflowJob::workflow_run_id.eq(run.id))
            .with(WorkflowJob::runner)
            .order_by(WorkflowJob::id)
            .get()
            .await?
        {
            let runner = job
                .runner
                .try_loaded()
                .and_then(|runner| runner.as_ref().map(|runner| runner.name.clone()));
            jobs.push(JobView {
                id: job.id,
                name: job.name.clone(),
                status: job.status,
                status_label: job.status.label(),
                runner,
                started_at: job.started_at,
                completed_at: job.completed_at,
            });
        }
        runs.push(RunView {
            id: run.id,
            workflow_name: run.workflow_name,
            workflow_path: run.workflow_path,
            event: run.event,
            reference: run.reference,
            sha: run.sha,
            status: run.status,
            status_label: run.status.label(),
            actor,
            created_at: run.created_at,
            jobs,
        });
    }

    Ok(runs)
}

async fn runners_for(repository_id: &u64) -> laravel::Result<Vec<RunnerView>> {
    let mut runners = Vec::new();
    for runner in Runner::query()
        .filter(Runner::repository_id.eq(repository_id))
        .order_by(Runner::name)
        .get()
        .await?
    {
        runners.push(RunnerView {
            id: runner.id,
            name: runner.name,
            token_prefix: runner.token_prefix,
            last_seen_at: runner.last_seen_at,
        });
    }

    Ok(runners)
}

fn definition_views(definitions: Vec<workflows::WorkflowDefinition>) -> Vec<DefinitionView> {
    definitions
        .into_iter()
        .map(|definition| DefinitionView {
            path: definition.path,
            name: definition.name,
            jobs: definition.jobs,
            events: definition.events,
            schedule: definition.schedule,
        })
        .collect()
}

/// `GET /{owner}/{repo}/actions`: workflow definitions, recent runs and registered runners.
pub async fn index(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let (root, owner_id, repository_id, branch) = (
        storage::root(),
        view.repository.owner_id,
        view.repository.id,
        view.repository.default_branch.clone(),
    );
    let definitions = blocking(move || workflows::definitions(&root, owner_id, repository_id, &branch)).await?;
    let runs = runs_for(&view.repository.id).await?;
    let runners = runners_for(&view.repository.id).await?;

    Ok(inertia::render(
        "Repositories/Actions",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            definitions => definition_views(definitions),
            runs,
            runners,
            can_admin => view.can_administer(),
            can_write => view.can_write(),
        },
    ))
}

/// `GET /{owner}/{repo}/actions/runs/{run}`: one run with its jobs and their build logs.
pub async fn show(
    auth: Auth<User>,
    Params((username, name, run)): Params<(String, String, u64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let Some(run_view) = WorkflowRun::query()
        .filter(WorkflowRun::id.eq(run) & WorkflowRun::repository_id.eq(view.repository.id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    let runs = runs_for(&view.repository.id).await?;
    let run_payload = runs
        .into_iter()
        .find(|candidate| candidate.id == run_view.id)
        .expect("the run was listed");
    let mut logs = Vec::new();
    for job in WorkflowJob::query()
        .filter(WorkflowJob::workflow_run_id.eq(run_view.id))
        .order_by(WorkflowJob::id)
        .get()
        .await?
    {
        let content: String = WorkflowJobLog::query()
            .filter(WorkflowJobLog::workflow_job_id.eq(job.id))
            .order_by(WorkflowJobLog::id)
            .get()
            .await?
            .into_iter()
            .map(|row| row.content)
            .collect();
        logs.push(JobLogView {
            job: job.id,
            name: job.name,
            content,
        });
    }

    let artifacts = artifacts_for(&run_view).await?;

    Ok(inertia::render(
        "Repositories/ActionRun",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            run => run_payload,
            logs,
            artifacts,
            can_write => view.can_write(),
        },
    ))
}

#[derive(Serialize)]
pub struct JobLogView {
    pub job: u64,
    pub name: String,
    pub content: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TriggerWorkflow {
    #[validate(required, max_length(80))]
    pub workflow: String,
    #[validate(max_length(100))]
    pub reference: Option<String>,
}

/// `POST /{owner}/{repo}/actions/runs`: starts a manual run of a workflow definition from the
/// default branch against the head of `reference` (default branch when omitted).
pub async fn store(
    auth: Auth<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<TriggerWorkflow>,
) -> laravel::Result<Redirect> {
    let view = Access::load(&auth, &username, &name).await?;
    if !view.can_write() {
        laravel::abort!(403);
    }
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let user = view.signed_in().clone();
    let (root, owner_id, repository_id, default_branch) = (
        storage::root(),
        view.repository.owner_id,
        view.repository.id,
        view.repository.default_branch.clone(),
    );
    let wanted = form.workflow.trim().to_lowercase();
    let definitions = blocking(move || workflows::definitions(&root, owner_id, repository_id, &default_branch)).await?;
    let Some(definition) = definitions
        .into_iter()
        .find(|definition| definition.name.to_lowercase() == wanted)
    else {
        invalid!(workflow => "No workflow with that name exists on the default branch.");
    };
    if !definition.events.iter().any(|event| event == "manual") {
        invalid!(workflow => "This workflow does not start manually; add \"manual\" to its \"on\" events.");
    }
    let branch = form
        .reference
        .as_deref()
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .unwrap_or(&view.repository.default_branch)
        .to_owned();
    let (root, owner_id, repository_id, wanted_ref) = (
        storage::root(),
        view.repository.owner_id,
        view.repository.id,
        branch.clone(),
    );
    let sha = blocking(move || {
        let repo = crate::git::engine::open(&root, owner_id, repository_id)?;
        Ok(crate::git::engine::resolve_commit(&repo, &format!("refs/heads/{wanted_ref}"))?.map(|id| id.to_string()))
    })
    .await?;
    let Some(sha) = sha else {
        invalid!(reference => "There is no such branch in this repository.");
    };
    let run = create!(WorkflowRun {
        repository: &view.repository,
        workflow_name: definition.name.as_str(),
        workflow_path: definition.path.as_str(),
        event: "manual",
        reference: branch.as_str(),
        sha: sha.as_str(),
        status: WorkflowStatus::Queued,
        created_by_id: Some(user.id),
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
    audit::record(
        &user,
        "workflow.dispatched",
        format!("Started {} on {}/{}", definition.name, view.repository.name, branch),
    )
    .await?;

    Ok(Redirect::to(format!(
        "/{}/{}/actions/runs/{}",
        view.owner.username(),
        view.repository.name,
        run.id
    ))
    .with("status", "Workflow started."))
}

/// `POST /{owner}/{repo}/actions/runs/{run}/cancel`: cancels a run; queued jobs become
/// cancelled, a job already claimed by a runner finishes and its result is ignored.
pub async fn cancel(
    auth: Auth<User>,
    Params((username, name, run)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load(&auth, &username, &name).await?;
    if !view.can_write() {
        laravel::abort!(403);
    }
    let user = view.signed_in().clone();
    let Some(mut row) = WorkflowRun::query()
        .filter(WorkflowRun::id.eq(run) & WorkflowRun::repository_id.eq(view.repository.id))
        .first()
        .await?
    else {
        laravel::abort!(404);
    };
    if row.status.is_finished() {
        invalid!(run => "That run has already finished.");
    }
    update!(row {
        status: WorkflowStatus::Cancelled
    })
    .await?;
    for mut job in WorkflowJob::query()
        .filter(WorkflowJob::workflow_run_id.eq(row.id))
        .get()
        .await?
    {
        if job.status == WorkflowStatus::Queued {
            update!(job {
                status: WorkflowStatus::Cancelled,
                completed_at: Some(laravel::now())
            })
            .await?;
        }
    }
    audit::record(
        &user,
        "workflow.cancelled",
        format!("Cancelled {} run {}", row.workflow_name, row.id),
    )
    .await?;

    Ok(Redirect::back().with("status", "Workflow run cancelled."))
}

// ---------------------------------------------------------------------------------------------
// Runner setup API (user token with write access)
// ---------------------------------------------------------------------------------------------

#[laravel::input]
#[validate(anyone)]
pub struct RegisterRunner {
    #[validate(required, max_length(80))]
    pub name: String,
}

#[laravel::query]
pub struct ArtifactQuery {
    pub filename: Option<String>,
}

fn artifacts_root() -> std::path::PathBuf {
    storage::root().join("workflow-artifacts")
}

/// `POST /api/repositories/{owner}/{repo}/runners`: registers a repository runner and returns
/// its token once.
pub async fn register_runner(
    Params((owner, name)): Params<(String, String)>,
    valid: ValidRequest<RegisterRunner>,
) -> laravel::Result<Response> {
    let (form, request) = valid.into_parts();
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(not_found());
    };
    if repository.is_archived() {
        return Ok(forbidden());
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(forbidden());
    }
    let runner_name = form.name.trim().to_owned();
    if !workflows::valid_name(&runner_name) {
        invalid!(name => "Runner names use letters, digits, '.', '_', '-' and spaces up to 80 characters.");
    }
    if Runner::query()
        .filter(Runner::repository_id.eq(repository.id) & Runner::name.eq(&runner_name))
        .exists()
        .await?
    {
        invalid!(name => "A runner with that name already exists.");
    }
    let (plaintext, hash, prefix) = Runner::generate_token();
    let runner = create!(Runner {
        repository: &repository,
        name: runner_name.as_str(),
        token_hash: hash.as_str(),
        token_prefix: prefix.as_str(),
        created_by_id: Some(user.id),
        last_seen_at: None,
    })
    .await?;

    Ok(Json(json!({
        "id": runner.id,
        "name": runner.name,
        "token": plaintext,
        "token_prefix": runner.token_prefix,
    }))
    .into_response())
}

/// `GET /api/repositories/{owner}/{repo}/runners`: lists the registered runners.
pub async fn list_runners(
    Params((owner, name)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(not_found());
    };
    if !repository.can_write(Some(&user)).await? {
        return Ok(forbidden());
    }
    let runners = runners_for(&repository.id).await?;

    Ok(Json(json!({ "runners": runners })).into_response())
}

/// `DELETE /api/repositories/{owner}/{repo}/runners/{runner}`: revokes a runner token.
pub async fn revoke_runner(
    Params((owner, name, runner)): Params<(String, String, u64)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(not_found());
    };
    if !repository.can_write(Some(&user)).await? {
        return Ok(forbidden());
    }
    let Some(row) = Runner::query()
        .filter(Runner::id.eq(runner) & Runner::repository_id.eq(repository.id))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    row.delete().await?;

    Ok(Json(json!({ "deleted": true })).into_response())
}

// ---------------------------------------------------------------------------------------------
// Runner agent API (runner token `gfn_…`)
// ---------------------------------------------------------------------------------------------

async fn authenticate_runner(request: &Request) -> laravel::Result<Option<Runner>> {
    let Some(value) = request.header("authorization") else {
        return Ok(None);
    };
    let Some(token) = value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer ")) else {
        return Ok(None);
    };
    Runner::find_by_token(token.trim()).await
}

fn runner_unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "message": "A runner token is required." })),
    )
        .into_response()
}

fn conflict(message: &str) -> Response {
    (StatusCode::CONFLICT, Json(json!({ "message": message }))).into_response()
}

/// `POST /api/runner/jobs/claim`: the runner claims the oldest queued job of its repository.
/// Returns 204 when there is nothing to do.
pub async fn claim_job(request: Request) -> laravel::Result<Response> {
    let Some(mut runner) = authenticate_runner(&request).await? else {
        return Ok(runner_unauthorized());
    };
    let runs = WorkflowRun::query()
        .filter(
            WorkflowRun::repository_id.eq(runner.repository_id)
                & WorkflowRun::status.is_in([WorkflowStatus::Queued, WorkflowStatus::InProgress]),
        )
        .order_by(WorkflowRun::id)
        .get()
        .await?;
    let mut claimed = None;
    for run in runs {
        let Some(mut job) = WorkflowJob::query()
            .filter(WorkflowJob::workflow_run_id.eq(run.id) & WorkflowJob::status.eq(WorkflowStatus::Queued))
            .order_by(WorkflowJob::id)
            .first()
            .await?
        else {
            continue;
        };
        let now: Timestamp = laravel::now().into();
        update!(job {
            status: WorkflowStatus::InProgress,
            runner_id: Some(runner.id),
            started_at: Some(now),
        })
        .await?;
        let mut run = run;
        if run.status != WorkflowStatus::InProgress {
            update!(run {
                status: WorkflowStatus::InProgress
            })
            .await?;
        }
        claimed = Some((run, job));
        break;
    }
    update!(runner {
        last_seen_at: Some(laravel::now())
    })
    .await?;
    let Some((run, job)) = claimed else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };

    let repository = Repository::first_where(Repository::id.eq(runner.repository_id)).await?;
    let owner = match &repository {
        Some(repository) => match repository.organization_id {
            Some(organization_id) => {
                crate::models::Organization::first_where(crate::models::Organization::id.eq(organization_id))
                    .await?
                    .map(|organization| organization.slug)
            }
            None => User::first_where(User::id.eq(repository.owner_id))
                .await?
                .map(|user| user.username),
        },
        None => None,
    };

    Ok(Json(json!({
        "job": {
            "id": job.id,
            "name": job.name,
            "command": job.command,
            "run_id": run.id,
            "workflow_name": run.workflow_name,
            "workflow_path": run.workflow_path,
            "ref": run.reference,
            "sha": run.sha,
            "owner": owner,
            "repository": repository.map(|repository| repository.name),
        }
    }))
    .into_response())
}

/// `POST /api/runner/jobs/{job}/logs`: appends a chunk of build log (raw request body, at most
/// 64 KiB) to a job the runner owns and is running.
pub async fn post_logs(Params(job): Params<u64>, mut request: Request) -> laravel::Result<Response> {
    let Some(mut runner) = authenticate_runner(&request).await? else {
        return Ok(runner_unauthorized());
    };
    let Some(row) = WorkflowJob::query().filter(WorkflowJob::id.eq(job)).first().await? else {
        return Ok(not_found());
    };
    if row.runner_id != Some(runner.id) {
        return Ok(not_found());
    }
    if row.status != WorkflowStatus::InProgress {
        return Ok(conflict("The job is no longer running."));
    }
    request.load_input().await?;
    let content = request
        .content()
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .unwrap_or_default();
    if content.len() > 64 * 1024 {
        invalid!(content => "A log chunk can be at most 64 KiB.");
    }
    let bytes = content.len();
    create!(WorkflowJobLog {
        workflow_job: &row,
        content: content.as_str(),
    })
    .await?;
    update!(runner {
        last_seen_at: Some(laravel::now())
    })
    .await?;

    Ok(Json(json!({ "appended": bytes })).into_response())
}

/// The result a runner reports when a job finishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum JobResult {
    Success,
    Failure,
}

#[laravel::input]
#[validate(anyone)]
pub struct CompleteJob {
    pub result: JobResult,
}

/// `POST /api/runner/jobs/{job}/complete`: the runner reports the job result. Once every job of
/// the run has finished the run gets its final status, and the run's combined result is recorded
/// as a commit status named after the workflow on the run's commit.
pub async fn complete_job(Params(job): Params<u64>, valid: ValidRequest<CompleteJob>) -> laravel::Result<Response> {
    let (form, request) = valid.into_parts();
    let Some(mut runner) = authenticate_runner(&request).await? else {
        return Ok(runner_unauthorized());
    };
    let Some(mut row) = WorkflowJob::query().filter(WorkflowJob::id.eq(job)).first().await? else {
        return Ok(not_found());
    };
    if row.runner_id != Some(runner.id) {
        return Ok(not_found());
    }
    if row.status != WorkflowStatus::InProgress {
        return Ok(conflict("The job is not running."));
    }
    let status = match form.result {
        JobResult::Success => WorkflowStatus::Success,
        JobResult::Failure => WorkflowStatus::Failure,
    };
    update!(row {
        status: status,
        completed_at: Some(laravel::now()),
    })
    .await?;
    let Some(run) = WorkflowRun::first_where(WorkflowRun::id.eq(row.workflow_run_id)).await? else {
        return Ok(not_found());
    };
    let jobs = WorkflowJob::query()
        .filter(WorkflowJob::workflow_run_id.eq(run.id))
        .get()
        .await?;
    let any_running = jobs.iter().any(|job| !job.status.is_finished());
    let final_status = if any_running || run.status == WorkflowStatus::Cancelled {
        None
    } else if jobs.iter().any(|job| job.status == WorkflowStatus::Failure) {
        Some(WorkflowStatus::Failure)
    } else {
        Some(WorkflowStatus::Success)
    };
    if let Some(final_status) = final_status {
        let mut run = run;
        update!(run { status: final_status }).await?;
        let state = match final_status {
            WorkflowStatus::Success => CommitState::Success,
            _ => CommitState::Failure,
        };
        statuses::record(
            &run.repository_id,
            &run.sha,
            &run.workflow_name,
            state,
            Some(format!(
                "Workflow {} ({})",
                run.workflow_name,
                final_status.label().to_lowercase()
            ))
            .as_deref(),
            None,
            None,
        )
        .await?;
    }
    update!(runner {
        last_seen_at: Some(laravel::now())
    })
    .await?;

    Ok(Json(json!({
        "job": row.id,
        "status": row.status,
        "run_status": WorkflowRun::first_where(WorkflowRun::id.eq(row.workflow_run_id))
            .await?
            .map(|run| run.status),
    }))
    .into_response())
}

#[derive(Serialize)]
pub struct ArtifactView {
    pub name: String,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
}

async fn artifacts_for(run: &WorkflowRun) -> laravel::Result<Vec<ArtifactView>> {
    Ok(WorkflowArtifact::query()
        .filter(WorkflowArtifact::workflow_run_id.eq(run.id))
        .order_by(WorkflowArtifact::name)
        .get()
        .await?
        .into_iter()
        .map(|artifact| ArtifactView {
            name: artifact.name,
            filename: artifact.filename,
            size_bytes: artifact.size_bytes,
            sha256: artifact.sha256,
        })
        .collect())
}

/// `POST /api/runner/jobs/{job}/artifacts/{name}?filename=`: the runner that owns a running job
/// uploads a build artifact for the job's run (raw body, at most 50 MiB). A second upload with
/// the same name replaces the artifact.
pub async fn upload_artifact(
    Params((job, name)): Params<(u64, String)>,
    Query(query): Query<ArtifactQuery>,
    mut request: Request,
) -> laravel::Result<Response> {
    let Some(mut runner) = authenticate_runner(&request).await? else {
        return Ok(runner_unauthorized());
    };
    let Some(row) = WorkflowJob::query().filter(WorkflowJob::id.eq(job)).first().await? else {
        return Ok(not_found());
    };
    if row.runner_id != Some(runner.id) {
        return Ok(not_found());
    }
    if row.status != WorkflowStatus::InProgress {
        return Ok(conflict("The job is no longer running."));
    }
    let Some(run) = WorkflowRun::first_where(WorkflowRun::id.eq(row.workflow_run_id)).await? else {
        return Ok(not_found());
    };
    let artifact_name = name.to_lowercase();
    if !store::valid_name(&artifact_name) {
        invalid!(name => "Artifact names use lowercase letters, digits, '.', '_' and '-', starting with a letter or digit.");
    }
    let filename = query.filename.clone().unwrap_or_else(|| format!("{artifact_name}.bin"));
    if !store::valid_filename(&filename) {
        invalid!(filename => "Filenames use letters, digits, '.', '_' and '-' up to 120 characters.");
    }
    request.load_input().await?;
    let bytes = request.content().map(|content| content.to_vec()).unwrap_or_default();
    if bytes.is_empty() {
        invalid!(body => "The artifact is empty.");
    }
    if bytes.len() > store::MAX_BYTES {
        invalid!(body => "Artifacts are limited to 50 MiB.");
    }
    let (root, repository_id, run_id) = (artifacts_root(), run.repository_id, run.id);
    let data = bytes.clone();
    let sha256 = blocking(move || Ok(store::store(&root, repository_id, run_id, &data)?)).await?;
    let size_bytes = bytes.len() as u64;
    let existing = WorkflowArtifact::query()
        .filter(WorkflowArtifact::workflow_run_id.eq(run.id) & WorkflowArtifact::name.eq(&artifact_name))
        .first()
        .await?;
    match existing {
        Some(mut artifact) => {
            let old_sha = artifact.sha256.clone();
            update!(artifact {
                workflow_job_id: Some(row.id),
                filename: filename.clone(),
                size_bytes: size_bytes,
                sha256: sha256.clone(),
                uploaded_by_runner_id: Some(runner.id),
            })
            .await?;
            if old_sha != sha256 {
                let (root, repository_id, run_id) = (artifacts_root(), run.repository_id, run.id);
                blocking(move || {
                    store::remove(&root, repository_id, run_id, &old_sha)?;
                    Ok(())
                })
                .await?;
            }
        }
        None => {
            create!(WorkflowArtifact {
                workflow_run_id: run.id,
                workflow_job_id: Some(row.id),
                name: artifact_name.as_str(),
                filename: filename.as_str(),
                size_bytes: size_bytes,
                sha256: sha256.as_str(),
                uploaded_by_runner_id: Some(runner.id),
            })
            .await?;
        }
    }
    update!(runner {
        last_seen_at: Some(laravel::now())
    })
    .await?;

    Ok(Json(json!({
        "name": artifact_name,
        "filename": filename,
        "size_bytes": size_bytes,
        "sha256": sha256,
    }))
    .into_response())
}

/// `GET /api/repositories/{owner}/{repo}/actions/runs/{run}/artifacts`: artifacts of a run.
pub async fn list_artifacts(
    Params((owner, name, run)): Params<(String, String, u64)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };
    let Some(run) = WorkflowRun::query()
        .filter(WorkflowRun::id.eq(run) & WorkflowRun::repository_id.eq(repository.id))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let artifacts = artifacts_for(&run).await?;

    Ok(Json(json!({ "artifacts": artifacts })).into_response())
}

/// `GET /api/repositories/{owner}/{repo}/actions/runs/{run}/artifacts/{name}`: downloads an
/// artifact with its stored filename.
pub async fn download_artifact(
    Params((owner, name, run, artifact)): Params<(String, String, u64, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };
    let Some(run) = WorkflowRun::query()
        .filter(WorkflowRun::id.eq(run) & WorkflowRun::repository_id.eq(repository.id))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let Some(row) = WorkflowArtifact::query()
        .filter(WorkflowArtifact::workflow_run_id.eq(run.id) & WorkflowArtifact::name.eq(artifact.to_lowercase()))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let (root, repository_id, run_id, sha) = (artifacts_root(), repository.id, run.id, row.sha256.clone());
    let Some(bytes) = blocking(move || Ok(store::read(&root, repository_id, run_id, &sha))).await? else {
        return Ok(not_found());
    };
    let mut response = bytes.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/octet-stream"),
    );
    if let Ok(value) = header::HeaderValue::from_str(&format!("attachment; filename=\"{}\"", row.filename)) {
        response.headers_mut().insert(header::CONTENT_DISPOSITION, value);
    }

    Ok(response)
}

/// `DELETE /api/repositories/{owner}/{repo}/actions/runs/{run}/artifacts/{name}`: removes an
/// artifact and its bytes (write access required).
pub async fn delete_artifact(
    Params((owner, name, run, artifact)): Params<(String, String, u64, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };
    let Some((repository, _owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(not_found());
    };
    if repository.is_archived() {
        return Ok(forbidden());
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(forbidden());
    }
    let Some(run) = WorkflowRun::query()
        .filter(WorkflowRun::id.eq(run) & WorkflowRun::repository_id.eq(repository.id))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let artifact_name = artifact.to_lowercase();
    let Some(row) = WorkflowArtifact::query()
        .filter(WorkflowArtifact::workflow_run_id.eq(run.id) & WorkflowArtifact::name.eq(&artifact_name))
        .first()
        .await?
    else {
        return Ok(not_found());
    };
    let (root, repository_id, run_id, sha) = (artifacts_root(), repository.id, run.id, row.sha256.clone());
    row.delete().await?;
    blocking(move || {
        store::remove(&root, repository_id, run_id, &sha)?;
        Ok(())
    })
    .await?;

    Ok(Json(json!({ "deleted": true, "name": artifact_name })).into_response())
}

/// Starts the workflows that listen to `push` for every branch ref that was pushed. Called by the
/// Git receive-pack handler after a successful push.
pub(crate) async fn dispatch_push(repository: &Repository, user: &User, refs: &[String]) -> laravel::Result<()> {
    let branches: Vec<String> = refs
        .iter()
        .filter_map(|reference| reference.strip_prefix("refs/heads/").map(str::to_owned))
        .collect();
    if branches.is_empty() {
        return Ok(());
    }
    let (root, owner_id, repository_id, default_branch) = (
        storage::root(),
        repository.owner_id,
        repository.id,
        repository.default_branch.clone(),
    );
    let definitions = blocking(move || workflows::definitions(&root, owner_id, repository_id, &default_branch)).await?;
    let definitions: Vec<workflows::WorkflowDefinition> = definitions
        .into_iter()
        .filter(|definition| definition.events.iter().any(|event| event == "push"))
        .collect();
    if definitions.is_empty() {
        return Ok(());
    }
    for branch in branches {
        let (root, owner_id, repository_id, wanted) =
            (storage::root(), repository.owner_id, repository.id, branch.clone());
        let sha = blocking(move || {
            let repo = crate::git::engine::open(&root, owner_id, repository_id)?;
            Ok(crate::git::engine::resolve_commit(&repo, &format!("refs/heads/{wanted}"))?.map(|id| id.to_string()))
        })
        .await?;
        let Some(sha) = sha else {
            continue;
        };
        for definition in &definitions {
            let run = create!(WorkflowRun {
                repository: repository,
                workflow_name: definition.name.as_str(),
                workflow_path: definition.path.as_str(),
                event: "push",
                reference: branch.as_str(),
                sha: sha.as_str(),
                status: WorkflowStatus::Queued,
                created_by_id: Some(user.id),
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
        }
    }

    Ok(())
}

/// The JSON body of an external workflow dispatch: `ref` names the branch to run on (the
/// default branch when omitted).
#[laravel::input]
#[validate(anyone)]
pub struct DispatchWorkflowApi {
    #[serde(rename = "ref")]
    #[validate(max_length(255))]
    pub reference: Option<String>,
}

/// `POST /api/repositories/{owner}/{repository}/actions/workflows/{workflow}/dispatches`: a
/// personal access token with write access starts a manual workflow run from an external
/// system. `workflow` is the workflow name or its file name (`ci` / `ci.json`), matched
/// case-insensitively against definitions on the default branch.
pub async fn dispatch_api(
    Params((owner, name, workflow)): Params<(String, String, String)>,
    valid: ValidRequest<DispatchWorkflowApi>,
) -> laravel::Result<Response> {
    let (form, request) = valid.into_parts();
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };
    let Some((repository, owner)) = Repository::lookup(&owner, &name).await? else {
        return Ok(not_found());
    };
    if repository.is_archived() {
        return Ok(forbidden());
    }
    if !repository.can_write(Some(&user)).await? {
        return Ok(forbidden());
    }
    let (root, owner_id, repository_id, default_branch) = (
        storage::root(),
        repository.owner_id,
        repository.id,
        repository.default_branch.clone(),
    );
    let definitions_branch = default_branch.clone();
    let definitions =
        blocking(move || workflows::definitions(&root, owner_id, repository_id, &definitions_branch)).await?;
    let wanted = workflow.trim().to_lowercase();
    let Some(definition) = definitions.into_iter().find(|definition| {
        definition.name.to_lowercase() == wanted
            || definition.path.rsplit('/').next().is_some_and(|file| {
                file.to_lowercase() == wanted || file.trim_end_matches(".json").to_lowercase() == wanted
            })
    }) else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "No workflow with that name exists on the default branch." })),
        )
            .into_response());
    };
    if !definition.events.iter().any(|event| event == "manual") {
        invalid!(workflow => "This workflow does not start manually; add \"manual\" to its \"on\" events.");
    }
    let branch = form
        .reference
        .as_deref()
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .unwrap_or(&default_branch)
        .to_owned();
    let (root, owner_id, repository_id, wanted_ref) =
        (storage::root(), repository.owner_id, repository.id, branch.clone());
    let sha = blocking(move || {
        let repo = crate::git::engine::open(&root, owner_id, repository_id)?;

        Ok(crate::git::engine::resolve_commit(&repo, &format!("refs/heads/{wanted_ref}"))?.map(|id| id.to_string()))
    })
    .await?;
    let Some(sha) = sha else {
        invalid!(reference => "There is no such branch in this repository.");
    };
    let run = create!(WorkflowRun {
        repository: &repository,
        workflow_name: definition.name.as_str(),
        workflow_path: definition.path.as_str(),
        event: "manual",
        reference: branch.as_str(),
        sha: sha.as_str(),
        status: WorkflowStatus::Queued,
        created_by_id: Some(user.id),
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
    audit::record(
        &user,
        "workflow.dispatched",
        format!("Started {} on {}/{} via API", definition.name, repository.name, branch),
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "run_id": run.id,
            "workflow": definition.name,
            "ref": branch,
            "sha": sha,
            "url": format!("/{}/{}/actions/runs/{}", owner.username(), repository.name, run.id),
        })),
    )
        .into_response())
}
