use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Process-wide counters rendered at `/metrics` in Prometheus text format. Every counter is
/// monotonic since process start; nothing is persisted, so a restart starts from zero.
pub struct Metrics {
    http_requests: AtomicU64,
    http_2xx: AtomicU64,
    http_3xx: AtomicU64,
    http_4xx: AtomicU64,
    http_5xx: AtomicU64,
    http_other: AtomicU64,
    http_duration_micros: AtomicU64,
    histogram_buckets: [AtomicU64; BUCKET_COUNT],
    histogram_count: AtomicU64,
    histogram_sum_micros: AtomicU64,
    git_upload_pack: AtomicU64,
    git_receive_pack: AtomicU64,
    lfs_uploads: AtomicU64,
    lfs_upload_bytes: AtomicU64,
    webhook_deliveries: AtomicU64,
    webhook_failures: AtomicU64,
    started_unix: u64,
}

/// Upper bounds of the request latency histogram buckets in seconds; the last bucket is +Inf.
pub const BUCKETS: [f64; 11] = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0];
/// Number of buckets including the +Inf one.
pub const BUCKET_COUNT: usize = BUCKETS.len() + 1;
/// The `le` labels rendered for the buckets, ending with `+Inf`.
pub const BUCKET_LABELS: [&str; BUCKET_COUNT] = [
    "0.005", "0.01", "0.025", "0.05", "0.1", "0.25", "0.5", "1", "2.5", "5", "10", "+Inf",
];

static METRICS: OnceLock<Metrics> = OnceLock::new();

/// The process-wide metrics registry.
pub fn get() -> &'static Metrics {
    METRICS.get_or_init(|| Metrics {
        http_requests: AtomicU64::new(0),
        http_2xx: AtomicU64::new(0),
        http_3xx: AtomicU64::new(0),
        http_4xx: AtomicU64::new(0),
        http_5xx: AtomicU64::new(0),
        http_other: AtomicU64::new(0),
        http_duration_micros: AtomicU64::new(0),
        histogram_buckets: std::array::from_fn(|_| AtomicU64::new(0)),
        histogram_count: AtomicU64::new(0),
        histogram_sum_micros: AtomicU64::new(0),
        git_upload_pack: AtomicU64::new(0),
        git_receive_pack: AtomicU64::new(0),
        lfs_uploads: AtomicU64::new(0),
        lfs_upload_bytes: AtomicU64::new(0),
        webhook_deliveries: AtomicU64::new(0),
        webhook_failures: AtomicU64::new(0),
        started_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default(),
    })
}

impl Metrics {
    pub fn record_http(&self, status: u16, elapsed: Duration) {
        self.http_requests.fetch_add(1, Ordering::Relaxed);
        self.http_duration_micros
            .fetch_add(elapsed.as_micros() as u64, Ordering::Relaxed);
        let bucket = match status / 100 {
            2 => &self.http_2xx,
            3 => &self.http_3xx,
            4 => &self.http_4xx,
            5 => &self.http_5xx,
            _ => &self.http_other,
        };
        bucket.fetch_add(1, Ordering::Relaxed);

        // Cumulative histogram: every bucket whose upper bound covers this request counts it,
        // and the +Inf bucket always does.
        self.histogram_count.fetch_add(1, Ordering::Relaxed);
        self.histogram_sum_micros
            .fetch_add(elapsed.as_micros() as u64, Ordering::Relaxed);
        let seconds = elapsed.as_secs_f64();
        let first = BUCKETS
            .iter()
            .position(|bound| seconds <= *bound)
            .unwrap_or(BUCKETS.len());
        for bucket in &self.histogram_buckets[first..] {
            bucket.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn inc_upload_pack(&self) {
        self.git_upload_pack.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_receive_pack(&self) {
        self.git_receive_pack.fetch_add(1, Ordering::Relaxed);
    }

    pub fn add_lfs_upload(&self, bytes: u64) {
        self.lfs_uploads.fetch_add(1, Ordering::Relaxed);
        self.lfs_upload_bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn record_webhook(&self, success: bool) {
        self.webhook_deliveries.fetch_add(1, Ordering::Relaxed);
        if !success {
            self.webhook_failures.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn http_requests(&self) -> u64 {
        self.http_requests.load(Ordering::Relaxed)
    }

    pub fn process_started_unix(&self) -> u64 {
        self.started_unix
    }

    pub fn http_latency_count(&self) -> u64 {
        self.histogram_count.load(Ordering::Relaxed)
    }

    pub fn upload_packs(&self) -> u64 {
        self.git_upload_pack.load(Ordering::Relaxed)
    }

    pub fn receive_packs(&self) -> u64 {
        self.git_receive_pack.load(Ordering::Relaxed)
    }

    pub fn lfs_uploads(&self) -> u64 {
        self.lfs_uploads.load(Ordering::Relaxed)
    }

    pub fn webhook_deliveries(&self) -> u64 {
        self.webhook_deliveries.load(Ordering::Relaxed)
    }
}

/// Renders every counter as Prometheus text exposition format.
pub fn render() -> String {
    let m = get();
    let mut out = String::new();
    counter(
        &mut out,
        "gitferrum_http_requests_total",
        "HTTP requests handled since process start.",
        m.http_requests.load(Ordering::Relaxed),
    );
    out.push_str("# HELP gitferrum_http_responses_total HTTP responses by status class.\n");
    out.push_str("# TYPE gitferrum_http_responses_total counter\n");
    for (label, counter) in [
        ("2xx", &m.http_2xx),
        ("3xx", &m.http_3xx),
        ("4xx", &m.http_4xx),
        ("5xx", &m.http_5xx),
        ("other", &m.http_other),
    ] {
        out.push_str(&format!(
            "gitferrum_http_responses_total{{status=\"{label}\"}} {}\n",
            counter.load(Ordering::Relaxed)
        ));
    }
    out.push_str("# HELP gitferrum_http_request_duration_seconds_sum Total time spent handling HTTP requests.\n");
    out.push_str("# TYPE gitferrum_http_request_duration_seconds_sum counter\n");
    out.push_str(&format!(
        "gitferrum_http_request_duration_seconds_sum {}\n",
        m.http_duration_micros.load(Ordering::Relaxed) as f64 / 1_000_000.0
    ));
    out.push_str("# HELP gitferrum_http_request_latency_seconds HTTP request latency histogram in seconds.\n");
    out.push_str("# TYPE gitferrum_http_request_latency_seconds histogram\n");
    for (index, label) in BUCKET_LABELS.iter().enumerate() {
        out.push_str(&format!(
            "gitferrum_http_request_latency_seconds_bucket{{le=\"{label}\"}} {}\n",
            m.histogram_buckets[index].load(Ordering::Relaxed)
        ));
    }
    out.push_str(&format!(
        "gitferrum_http_request_latency_seconds_sum {:.6}\n",
        m.histogram_sum_micros.load(Ordering::Relaxed) as f64 / 1_000_000.0
    ));
    out.push_str(&format!(
        "gitferrum_http_request_latency_seconds_count {}\n",
        m.histogram_count.load(Ordering::Relaxed)
    ));
    counter(
        &mut out,
        "gitferrum_git_upload_pack_total",
        "Git upload-pack requests (fetches, clones).",
        m.git_upload_pack.load(Ordering::Relaxed),
    );
    counter(
        &mut out,
        "gitferrum_git_receive_pack_total",
        "Git receive-pack requests (pushes).",
        m.git_receive_pack.load(Ordering::Relaxed),
    );
    counter(
        &mut out,
        "gitferrum_lfs_uploads_total",
        "Git LFS objects stored.",
        m.lfs_uploads.load(Ordering::Relaxed),
    );
    counter(
        &mut out,
        "gitferrum_lfs_upload_bytes_total",
        "Bytes stored through Git LFS uploads.",
        m.lfs_upload_bytes.load(Ordering::Relaxed),
    );
    counter(
        &mut out,
        "gitferrum_webhook_deliveries_total",
        "Outbound webhook delivery attempts.",
        m.webhook_deliveries.load(Ordering::Relaxed),
    );
    counter(
        &mut out,
        "gitferrum_webhook_failures_total",
        "Outbound webhook deliveries that errored or answered with a non-2xx status.",
        m.webhook_failures.load(Ordering::Relaxed),
    );
    out.push_str("# HELP gitferrum_process_start_time_seconds Unix time the process started.\n");
    out.push_str("# TYPE gitferrum_process_start_time_seconds gauge\n");
    out.push_str(&format!("gitferrum_process_start_time_seconds {}\n", m.started_unix));

    out
}

fn counter(out: &mut String, name: &str, help: &str, value: u64) {
    out.push_str(&format!("# HELP {name} {help}\n"));
    out.push_str(&format!("# TYPE {name} counter\n"));
    out.push_str(&format!("{name} {value}\n"));
}

#[cfg(test)]
mod tests {
    use super::{get, render};

    #[test]
    fn rendered_metrics_are_prometheus_text() {
        get().inc_upload_pack();
        let text = render();
        assert!(text.contains("# TYPE gitferrum_http_requests_total counter"));
        assert!(text.contains("gitferrum_git_upload_pack_total "));
        assert!(text.contains("gitferrum_process_start_time_seconds "));
        let upload_line = text
            .lines()
            .find(|line| line.starts_with("gitferrum_git_upload_pack_total "))
            .expect("upload-pack line");
        let value: u64 = upload_line
            .rsplit(' ')
            .next()
            .expect("a value")
            .parse()
            .expect("a number");
        assert!(value >= 1);
    }
}
