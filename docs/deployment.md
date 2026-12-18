# Deployment

GitFerrum ships as one Rust binary (built with `cargo`), the frontend assets `npm run build`
writes to `public/build/`, a PostgreSQL database, and a directory tree on disk for bare Git
repositories and Git LFS objects. This guide covers building, configuring, running, backing up
and monitoring a deployment; [upgrading.md](upgrading.md) covers version upgrades.

## Requirements

- Rust 1.100.1 (edition 2024) and Cargo, to build the binary
- Node.js 22+ and npm, to build the frontend
- PostgreSQL (CI runs the suite against `postgres:18-alpine`)
- A process manager such as systemd, and optionally a TLS-terminating reverse proxy

## Building

```bash
cargo build --release                 # -> target/release/GitFerrum
npm ci && npm run build               # -> public/build/
```

## What goes on the server

Run the binary from the application directory, the one that contains `public/`,
`resources/views/` and `storage/`. If the process manager starts it from elsewhere, set
`APP_BASE_PATH` to that directory (in the process environment, not in `.env` — `.env` itself is
read from the starting directory).

The binary contains the migrations and the console commands, so no source tree or Rust
toolchain is needed on the server; the frontend build (`public/build/`) is.

## Environment

At minimum in `.env` (or the process environment):

```ini
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://git.example.com
DATABASE_URL=postgres://gitferrum:***@db.internal/gitferrum
```

Generate the key once with `./target/release/GitFerrum key:generate --show` (or
`laravel key:generate --show` from the project directory) and keep it secret: it encrypts
cookies and sessions. Never turn `APP_DEBUG` on in production — error pages then include
details for anyone to see.

| Variable | Default | Purpose |
| --- | --- | --- |
| `GIT_STORAGE_PATH` | `storage/repositories` | Root of bare repositories (`users/{owner_id}/{repo_id}.git`), push locks (`locks/`) and Git LFS objects (`lfs/{repo_id}/xx/{oid}`) |
| `APP_BASE_PATH` | working directory | Application directory when the binary starts elsewhere |
| `SERVER_HOST` / `SERVER_PORT` | `127.0.0.1` / `8000` | Listen address; set `SERVER_HOST=0.0.0.0` in a container |
| `SERVER_SHUTDOWN_TIMEOUT` | `20` | Seconds to let in-flight requests finish on `SIGTERM` |
| `SERVER_MAX_CONNECTIONS` | `8192` | Concurrent connection cap (`0` disables) |
| `SERVER_IDLE_TIMEOUT` | `75` | Seconds before an idle connection is closed |
| `LOG_CHANNEL` / `LOG_LEVEL` | `stderr` / `info` | Where logs go and how much is kept |
| `LOG_FORMAT=json` | unset | JSON log lines; the access log line carries `method`, `path`, `status`, `duration_ms` |
| `SESSION_DRIVER` / `CACHE_STORE` | `database` | Session and cache stores (see `.env.example`); rate-limit counters live in the cache store, so use a store shared by every app instance (database or Redis) |
| `AWS_BUCKET` + `AWS_ENDPOINT` / `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY` / `AWS_DEFAULT_REGION` / `AWS_USE_PATH_STYLE_ENDPOINT` | unset | When a bucket is set, registry and package blobs live in that S3-compatible bucket instead of on disk (see [Registry and package storage](#registry-and-package-storage)) |

## Database

Migrations run from the binary as part of the deploy, once, before the new build serves
requests:

```bash
./target/release/GitFerrum migrate --force
```

(`laravel migrate --force` from the project directory runs the same command through the CLI.)
With several instances, run migrations from only one of them.

## Storage

Everything under `GIT_STORAGE_PATH` belongs to the service user and must never be served by
the web server or reverse proxy:

```
$GIT_STORAGE_PATH/
  users/{owner_id}/{repo_id}.git/   bare Git repositories (path built from database ids only)
  locks/{owner_id}-{repo_id}.lock   per-repository update locks
  lfs/{repo_id}/xx/{oid}            stored Git LFS objects
```

Backups copy `users/` and `lfs/` (see below); `locks/` is ephemeral. Keep the directory on a
filesystem with enough room for the largest pushes and run it with permissions that only the
service user can read (`chmod 700` on the root).

## Registry and package storage

The registries — container images (`registry`), npm (`npm`), Composer (`composer`), crates
(`registry`), generic packages (`packages`) and workflow artifacts (`workflow-artifacts`) — keep
their uploaded bytes as objects. By default those objects are files under `GIT_STORAGE_PATH`,
next to the bare repositories. Set `AWS_BUCKET` (plus the rest of the bucket's settings) to keep
them in an S3-compatible bucket instead:

```ini
AWS_BUCKET=gitferrum
AWS_ENDPOINT=https://s3.example.com
AWS_DEFAULT_REGION=us-east-1
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_USE_PATH_STYLE_ENDPOINT=true   # for MinIO-style, path-addressed services
```

The object key mirrors the on-disk layout relative to `GIT_STORAGE_PATH`: the namespace path
followed by `packages/<repository_id>/<package_id>/<sha256>.bin` — for example
`packages/registry/packages/3/12/<sha256>.bin` for a container blob. A bucket and a filesystem
root therefore hold the same tree, and moving between them is a copy. Without `AWS_BUCKET`
nothing changes: everything is on disk.

The bare Git repositories and the Git LFS objects are not affected — the Git engine needs real
files, so those stay under `GIT_STORAGE_PATH` and are what `backup:create` copies. Back the
bucket up with the bucket's own tooling (versioning, replication or a sync).

## Running the server

```bash
./target/release/GitFerrum                       # listens on 127.0.0.1:8000
./target/release/GitFerrum serve --port 8000     # explicit form used during development
```

Run it under a process manager so it starts with the machine and restarts when it stops.
Example systemd unit (adjust paths and user):

```ini
[Unit]
Description=GitFerrum
After=network.target postgresql.service

[Service]
User=gitferrum
WorkingDirectory=/srv/gitferrum
EnvironmentFile=/srv/gitferrum/.env
ExecStart=/srv/gitferrum/GitFerrum
Restart=on-failure
KillSignal=SIGTERM
TimeoutStopSec=30

[Install]
WantedBy=multi-user.target
```

On `SIGTERM` the server stops accepting connections and gives in-flight requests
`SERVER_SHUTDOWN_TIMEOUT` seconds; keep that below the unit's `TimeoutStopSec`.

## Reverse proxy

Terminate TLS at the proxy and forward to `127.0.0.1:8000`. Two settings matter for Git and
LFS:

- Request bodies must not be buffered into a size limit smaller than the largest push or LFS
  upload you accept (for nginx, raise `client_max_body_size` or stream to disk); generous
  read timeouts are needed for large clones and pushes.
- Tell Laravel to trust the proxy so generated URLs use `https://` and the client IP is right:
  add `middleware.trust_proxies([...])` in `src/app.rs` with the proxy addresses.

`/metrics` is unauthenticated by design: restrict it at the proxy if the deployment should
not publish it. `/up` is the liveness endpoint for load balancers and monitors.

## Health, metrics and logs

- `GET /up` — `200` once the application has started; point the load balancer's health check
  here.
- `GET /metrics` — Prometheus text format: request latency histogram
  `gitferrum_http_request_latency_seconds` (buckets, sum, count), `gitferrum_http_requests_total`,
  `gitferrum_http_responses_total{status="2xx|3xx|4xx|5xx|other"}`,
  `gitferrum_http_request_duration_seconds_sum`, `gitferrum_git_upload_pack_total`,
  `gitferrum_git_receive_pack_total`, `gitferrum_lfs_uploads_total`,
  `gitferrum_lfs_upload_bytes_total`, `gitferrum_webhook_deliveries_total`,
  `gitferrum_webhook_failures_total`, `gitferrum_process_start_time_seconds`. Counters live in
  memory and reset when the process restarts.
- One structured access log line per request is written through `tracing` (`method`, `path`,
  `status`, `duration_ms`). With `LOG_FORMAT=json` each line is a JSON object.

## Bundled runner

Register a runner for a repository from its Actions page (the token is shown once), then start
the bundled runner as a separate unprivileged OS user, not inside the web process:

```sh
./GitFerrum runner:work --server http://127.0.0.1:8000 --token <runner token> \
  --workspace storage/runner
```

It needs the `bwrap` (bubblewrap) binary; jobs run inside a bubblewrap sandbox with only their
checkout directory writable and network enabled unless `--no-network` is passed. Use `--once` to
claim at most one job (cron), and `--no-sandbox` only for local development. Workflow job objects
need a `run` command (`{"name": "build", "run": "cargo build"}`); name-only jobs are run by
external runners implementing the same claim/logs/complete API.

## SSH transport

Generate a host key once (the default path is `storage/ssh_host_ed25519_key`):

```sh
ssh-keygen -t ed25519 -N '' -f storage/ssh_host_ed25519_key
```

Then run the SSH server alongside the web process, for example as a second systemd service:

```sh
./GitFerrum ssh:serve --bind 0.0.0.0:2222 --host-key storage/ssh_host_ed25519_key
```

Clients clone with `git clone ssh://git@host:2222/{owner}/{repo}.git` after registering their
key in Settings → SSH keys (or adding a deploy key in repository settings). Clone, fetch and
push are served; a read-only deploy key can only fetch.

## Background work

Nothing in GitFerrum needs a queue worker: notifications are database rows and webhooks are
delivered inline with a 5 second timeout. The scheduler does matter for scheduled workflows: it
runs `workflows:run-due` every minute (plus the starter kit's sample `inspire` entry), which
starts the workflows whose `schedule` cron expression matches the current UTC minute. Add one
cron entry so due workflows start:

```cron
* * * * * cd /srv/gitferrum && ./GitFerrum schedule:run >> /dev/null 2>&1
```

Operational maintenance commands are run from cron or by hand in the application directory:

```bash
./GitFerrum integrity:check [--repository ID]       # verify every ref resolves; no changes
./GitFerrum lfs:prune [--repository ID] [--dry-run] # delete unreferenced LFS objects
./GitFerrum repo:prune [--repository ID] [--dry-run]# delete unreachable loose Git objects
```

Run the pruning commands with `--dry-run` first and review the listing.

## Backups

`backup:create` copies bare repositories and LFS objects into a directory together with a
manifest of sizes and sha256 hashes; the database is not part of it, so dump PostgreSQL too.

```bash
./GitFerrum backup:create /srv/backups/2026-12-16
./GitFerrum backup:verify /srv/backups/2026-12-16
pg_dump --format=custom "$DATABASE_URL" > /srv/backups/2026-12-16/database.dump
```

`backup:verify` re-hashes every manifest entry and lists missing or changed files without
modifying anything. A backup is only proven once it has been restored; a recovery exercise on a
spare host or a scratch database goes:

1. Create an empty database and restore the dump into it (`pg_restore --clean --if-exists -d
   "$DATABASE_URL" database.dump`).
2. Point `GIT_STORAGE_PATH` at an empty directory.
3. `./GitFerrum backup:restore /srv/backups/2026-12-16` — it verifies the manifest first, copies
   missing files, and refuses to overwrite a destination file whose content differs.
4. Start the server and check: `/up` returns 200, `./GitFerrum integrity:check` reports every
   repository clean, a repository page renders and a `git clone` of a private repository with a
   personal access token works.
5. Take a fresh backup of the restored system and run `backup:verify` on it.

## Deploying (CI)

The repository ships an optional CI deploy pipeline in `.github/workflows/deploy.yml`. Every push
to `main`:

1. the `rust` and `frontend` jobs run the same checks as `ci.yml`, so a red gate stops the
   release;
2. the `build` job compiles the binary (`cargo build --release --locked`), builds the dashboard,
   and uploads `payload.tar.gz` and `payload.sha256` as the `gitferrum-release` artifact of that
   run;
3. the `deploy` job connects with an SSH key to the host, where a forced command (for example
   `/usr/local/bin/gh-actions-gitferrum`, allowlist `status` and `deploy <run-id> <sha>`) runs
   `deploy <run-id> <sha>`.

All host-specific values live in repository configuration and on the host, not in the workflow:

| Where | Name | Purpose |
| --- | --- | --- |
| repository secret | `DEPLOY_HOST` | SSH host (hostname or address) |
| repository secret | `DEPLOY_USER` | SSH user |
| repository secret | `DEPLOY_SSH_KEY` | private key allowed by the forced command |
| repository variable | `DEPLOY_URL` | public base URL checked at `/up` |

The runner never pushes a payload. The host side, `deploy/deploy.sh`, pulls the artifact of that
run from the GitHub API with the host's own `gh` login, checks the sha256 before unpacking, then:

- installs the release into `<app root>/releases/<sha>/` (binary, `public/`, `resources/`);
- runs `migrate --force` as the service user, optionally through a secret-manager wrapper;
- flips `<app root>/current` atomically, restarts the web unit (and the SSH unit when
  configured), and requires the health URL to answer 200 — on failure it restores the previous
  symlink;
- keeps the five newest releases.

`deploy/deploy.sh` reads its host settings from `/etc/gitferrum/deploy.env` (override with
`GITFERRUM_DEPLOY_ENV`): `DEPLOY_REPO`, `DEPLOY_APP_ROOT`, `DEPLOY_APP_USER`, `DEPLOY_SERVICE`,
`DEPLOY_SSH_SERVICE`, `DEPLOY_HEALTH_URL`, `DEPLOY_SECRET_WRAPPER` (an optional command prefix
that supplies the app environment from a secret manager) and `DEPLOY_KEEP_RELEASES`. A minimal
example:

```ini
DEPLOY_REPO=owner/GitFerrum
DEPLOY_APP_ROOT=/opt/gitferrum
DEPLOY_APP_USER=gitferrum
DEPLOY_SERVICE=gitferrum.service
DEPLOY_SSH_SERVICE=gitferrum-ssh.service
DEPLOY_HEALTH_URL=http://127.0.0.1:8000/up
DEPLOY_KEEP_RELEASES=5
```

Re-reading itself from the repository at the sha being deployed makes a fix to the deploy script
take effect with the release that carries it.

## Security checklist

- `APP_DEBUG=false`, `APP_ENV=production`, a production-only `APP_KEY`.
- HTTPS only, terminated at the proxy; the service listens on loopback or a private network.
- PostgreSQL reachable only from the application host with a dedicated role and password.
- `GIT_STORAGE_PATH` readable only by the service user and outside every web root.
- Restrict `/metrics` at the proxy if it should not be public; keep `/up` reachable for checks.
- Watch the logs for `5xx` responses and webhook failures (`gitferrum_webhook_failures_total`);
  see [security.md](security.md) for the authentication, authorization and Git hardening rules.
- Run `integrity:check` and a `backup:verify` regularly and repeat the restore exercise above
  before relying on a backup.
