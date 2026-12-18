pub mod backup;
pub mod browse;
pub mod edit;
pub mod engine;
pub mod error;
pub mod gc;
pub mod lfs;
pub mod maintenance;
pub mod merge;
pub mod mirror;
pub mod repack;
pub mod storage;
pub mod summary;
pub mod templates;
pub mod transport;
pub mod workflows;

pub use error::GitError;

/// Runs blocking Git work off the async runtime's worker threads. Handlers call this for
/// repository and pack operations so they don't stall other requests. A blocking worker
/// otherwise wouldn't see the request's Laravel context, so config lookups like
/// [`storage::root`] have to go through `laravel::task::spawn_blocking`.
pub async fn blocking<T, F>(work: F) -> Result<T, GitError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, GitError> + Send + 'static,
{
    match laravel::task::spawn_blocking(work).await {
        Ok(result) => result,
        Err(error) => Err(GitError::invalid(format!("the git task failed: {error}"))),
    }
}
