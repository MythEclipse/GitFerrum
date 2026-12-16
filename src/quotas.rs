use std::path::Path;

/// Sums file sizes and counts files under a directory; unreadable entries count as zero.
pub fn directory_usage(path: &Path) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    let Ok(entries) = std::fs::read_dir(path) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            let (child_bytes, child_files) = directory_usage(&entry.path());
            bytes += child_bytes;
            files += child_files;
        } else if kind.is_file() {
            bytes += entry.metadata().map(|metadata| metadata.len()).unwrap_or(0);
            files += 1;
        }
    }

    (bytes, files)
}

/// Turns a quota in megabytes into bytes; zero means unlimited (`None`).
pub fn limit_bytes(megabytes: u64) -> Option<u64> {
    if megabytes == 0 {
        None
    } else {
        Some(megabytes.saturating_mul(1024 * 1024))
    }
}
