# Profiling

How to find where GitFerrum spends time. There is no built-in profiler switch: the
`gitferrum_http_request_latency_seconds` histogram in `/metrics`, the per-request
`tracing` log line (`duration_ms` with method, path and status) and standard Linux
profiling tools on a release build are enough to locate the slow path, and using them
does not change production behaviour.

## What is already measurable

- `GET /metrics` (Prometheus text) exposes request counts by status class, the total
  request time (`gitferrum_http_request_duration_seconds_sum`), and a cumulative
  latency histogram with buckets
  `0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10, +Inf` seconds
  (`gitferrum_http_request_latency_seconds_bucket{le="…"}`, `_sum`, `_count`).
  Scratch the histogram deltas before and after a change:
  `curl -s http://localhost:8000/metrics | grep http_request_latency_seconds`.
- With `LOG_CHANNEL=stderr`/tracing enabled, every request logs one `request` line with
  `method`, `path`, `status` and `duration_ms`.
- Git traffic has its own counters (`gitferrum_git_upload_pack_total`,
  `gitferrum_git_receive_pack_total`, LFS and webhook counters) and the Git server
  helpers print durations through `tracing`.
- Console commands and the scheduler run in the same binary; time them with
  `time ./target/release/GitFerrum <command>` (for example `integrity:check`,
  `workflows:run-due`, `repo:prune`).

## Sampling CPU on a running server

Build a release binary with frame pointers and the debug symbols the distro's `perf`
needs, then profile the process under a real workload:

```sh
RUSTFLAGS="-C force-frame-pointers=y" cargo build --release
./target/release/GitFerrum serve &        # or the command that starts the server
PID=$(pgrep -f 'GitFerrum serve' | head -1)
perf record -F 99 -g --call-graph dwarf -p "$PID" -- sleep 30
perf report --stdio | head -40
```

Generate load from another terminal while `perf record` runs: repeat the endpoints
you suspect with `hey`/`wrk`/`curl` loops, or run a real `git clone`, `git fetch` and
`git push` against the repository. For a flame graph, convert the recording with
`perf script | flamegraph.pl > profile.svg` (Brendan Gregg's FlameGraph scripts) or run
`cargo flamegraph --release -- <args>` to profile a whole command such as `serve`.

On a running process, `perf top -p "$PID"` is useful for a quick live view. For blocking
and syscall time (`git` pack handling, database waits, file system work) use
`perf record -e sched:sched_stat_sleep` or `strace -c -p "$PID"` for a short window.

## Profiling the database and Git paths

- Database: PostgreSQL's `EXPLAIN (ANALYZE, BUFFERS)` on the slow query plus
  `pg_stat_statements` (enable the extension) ranks queries by total time and tells you
  which statement to explain.
- Git: every repository operation opens the bare repository under the storage root and
  works through gix. Reproduce slow clones, fetches and pushes with the repository
  checked out on the same host, then `perf record` the server process during the
  operation; compare against `git` CLI runs over the same repository to separate gix
  cost from network and compression cost.
- Webhooks time out at 5 seconds by design; count failures with
  `gitferrum_webhook_failures_total` rather than profiling the request.

## Interpreting the results

A latency histogram tail (bucket 1 s and up) with a low average usually means a few
slow endpoints (large tree listings, diffs, big clones); high counts in the small
buckets with a large `_sum` means uniformly slow database or file system work. Verify a
fix by repeating the same load before and after and comparing the `le` bucket counts
rather than single samples.
