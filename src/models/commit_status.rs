use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Repository, User};

/// The state a commit status can report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum CommitState {
    Pending,
    Success,
    Failure,
    Error,
}

impl CommitState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Success => "Success",
            Self::Failure => "Failure",
            Self::Error => "Error",
        }
    }

    pub fn is_success(self) -> bool {
        self == Self::Success
    }
}

/// One status (for example a CI job) reported for a commit by a context name. The newest report
/// for a (repository, sha, context) replaces the previous one.
#[model]
pub struct CommitStatus {
    pub id: u64,
    pub repository_id: u64,
    pub sha: String,
    pub context: String,
    pub state: CommitState,
    pub description: Option<String>,
    pub target_url: Option<String>,
    pub creator_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub creator: BelongsTo<Option<User>>,
}
