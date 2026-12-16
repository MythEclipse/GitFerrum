use crate::models::{LfsObject, LfsQuota};

/// Total bytes of the LFS objects recorded for a repository.
pub async fn usage_bytes(repository_id: u64) -> laravel::Result<i64> {
    let rows = LfsObject::query()
        .filter(LfsObject::repository_id.eq(repository_id))
        .get()
        .await?;

    Ok(rows.iter().map(|row| row.size).sum())
}

/// The repository's LFS quota in bytes, or `None` when it is unlimited.
pub async fn quota_bytes(repository_id: u64) -> laravel::Result<Option<i64>> {
    Ok(LfsQuota::first_where(LfsQuota::repository_id.eq(repository_id))
        .await?
        .map(|row| row.quota_bytes))
}

/// Whether storing `extra` more bytes would stay within `quota` (when one is set) given the
/// repository's current `usage`. `replacing` is the size of an object that would be overwritten,
/// which frees its bytes first.
pub fn fits(quota: Option<i64>, usage: i64, replacing: i64, extra: i64) -> bool {
    match quota {
        Some(limit) => usage - replacing + extra <= limit,
        None => true,
    }
}
