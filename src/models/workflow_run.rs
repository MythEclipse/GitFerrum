use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Repository, User, WorkflowJob, WorkflowStatus};

/// One execution of a workflow definition: the ref and commit it ran for, who started it and the
/// combined status of its jobs.
#[model]
pub struct WorkflowRun {
    pub id: u64,
    pub repository_id: u64,
    pub workflow_name: String,
    pub workflow_path: String,
    pub event: String,
    pub reference: String,
    pub sha: String,
    pub status: WorkflowStatus,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
    #[has_many]
    pub jobs: HasMany<WorkflowJob>,
}
