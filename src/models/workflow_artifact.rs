use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Runner, WorkflowJob, WorkflowRun};

/// One build artifact uploaded by a runner for a workflow run: the original filename, size and
/// sha256. The bytes live under the artifacts storage directory keyed by the sha256.
#[model]
pub struct WorkflowArtifact {
    pub id: u64,
    pub workflow_run_id: u64,
    pub workflow_job_id: Option<u64>,
    pub name: String,
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub uploaded_by_runner_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub workflow_run: BelongsTo<WorkflowRun>,
    #[belongs_to]
    pub workflow_job: BelongsTo<Option<WorkflowJob>>,
    #[belongs_to]
    pub uploaded_by_runner: BelongsTo<Option<Runner>>,
}
