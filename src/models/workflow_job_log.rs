use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::WorkflowJob;

/// One chunk of build log output posted by the runner that claimed a job.
#[model]
pub struct WorkflowJobLog {
    pub id: u64,
    pub workflow_job_id: u64,
    pub content: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub workflow_job: BelongsTo<WorkflowJob>,
}
