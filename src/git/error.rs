use laravel::errors::Status;

/// Errors raised by the Git engine. Handler-facing failures carry a status so a malformed or
/// unauthorized Git operation answers with the right HTTP code instead of a generic `500`.
#[derive(Debug, thiserror::Error, Status)]
pub enum GitError {
    #[error("git error: {0}")]
    #[status(500)]
    Gix(#[from] gix::Error),

    #[error("io error: {0}")]
    #[status(500)]
    Io(#[from] std::io::Error),

    #[error("the repository is not available")]
    #[status(404)]
    NotFound,

    #[error("{0}")]
    #[status(400)]
    Invalid(String),

    #[error("{0}")]
    #[status(400)]
    Protocol(String),

    #[error("the repository is locked by another operation")]
    #[status(503)]
    Locked,

    #[error("the merge conflicts in {}", .0.join(", "))]
    #[status(409)]
    Conflict(Vec<String>),
}

impl GitError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }

    pub fn protocol(message: impl Into<String>) -> Self {
        Self::Protocol(message.into())
    }

    pub fn conflict(paths: Vec<String>) -> Self {
        Self::Conflict(paths)
    }
}
