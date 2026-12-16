use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::models::{Repository, User};

/// A repository-scoped runner credential. Only the SHA-256 hash of the runner token is stored;
/// the plaintext is shown once when the runner is registered.
#[model]
pub struct Runner {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub token_hash: String,
    pub token_prefix: String,
    pub created_by_id: Option<u64>,
    pub last_seen_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}

/// Status shared by workflow runs and their jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowStatus {
    Queued,
    InProgress,
    Success,
    Failure,
    Cancelled,
}

impl WorkflowStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::InProgress => "In progress",
            Self::Success => "Success",
            Self::Failure => "Failure",
            Self::Cancelled => "Cancelled",
        }
    }

    pub fn is_finished(self) -> bool {
        matches!(self, Self::Success | Self::Failure | Self::Cancelled)
    }
}

const RUNNER_TOKEN_PREFIX: &str = "gfn_";

impl Runner {
    pub fn generate_token() -> (String, String, String) {
        let mut bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        let plaintext = format!("{RUNNER_TOKEN_PREFIX}{}", hex::encode(bytes));
        let hash = Self::hash(&plaintext);
        let prefix = plaintext.chars().take(RUNNER_TOKEN_PREFIX.len() + 8).collect();

        (plaintext, hash, prefix)
    }

    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token.as_bytes()))
    }

    /// Finds the runner matching a runner token, if any.
    pub async fn find_by_token(plaintext: &str) -> laravel::Result<Option<Self>> {
        if !plaintext.starts_with(RUNNER_TOKEN_PREFIX) {
            return Ok(None);
        }

        Self::first_where(Self::token_hash.eq(Self::hash(plaintext))).await
    }
}
