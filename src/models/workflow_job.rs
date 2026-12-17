use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Runner, WorkflowJobLog, WorkflowRun, WorkflowStatus};

/// One job of a workflow run. Jobs are queued when a run starts and claimed by runners of the
/// same repository; the application never executes repository code itself.
#[model]
pub struct WorkflowJob {
    pub id: u64,
    pub workflow_run_id: u64,
    pub name: String,
    /// Shell command this job runs, from the workflow definition; empty for name-only jobs.
    pub command: String,
    pub status: WorkflowStatus,
    pub runner_id: Option<u64>,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub workflow_run: BelongsTo<WorkflowRun>,
    #[belongs_to]
    pub runner: BelongsTo<Option<Runner>>,
    #[has_many]
    pub logs: HasMany<WorkflowJobLog>,
}
