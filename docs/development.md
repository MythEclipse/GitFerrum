# Development

## Requirements

- Rust 1.100.1 (edition 2024) and Cargo
- Node.js 22+ and npm (the starter kit's package manager)
- PostgreSQL
- The Laravel CLI (`laravel`) 0.5.3 or `cargo run --` for console commands

## Setup

```bash
cp .env.example .env          # if you don't have one yet
# set DATABASE_URL, APP_KEY, ...
laravel migrate
npm install
npm run build                 # or `npm run dev` for the Vite dev server
```

Run everything:

```bash
cargo run -- serve --port 8000   # http://127.0.0.1:8000
npm run dev:vite                 # in another terminal for hot reload
```

## Tests

```bash
cargo test
```

- Tests use `.env.testing` (or `.env`) for `DATABASE_URL`, with `refresh_database()` rolling
  each test back.
- `src/testing.rs` gives every test application its own temporary `GIT_STORAGE_PATH`, so the
  Git tests never collide on repository ids.
- `tests/git_transport.rs` and part of `tests/git_http.rs` drive `gix` directly to build real
  commits and packs; no system `git` is needed for the test suite.

Frontend checks:

```bash
npx tsc --noEmit
npm run build
```

Formatting: `rustfmt` is configured by `rustfmt.toml` (`max_width = 120`); run it with
`rustfmt --edition 2024 --config-path rustfmt.toml <files>` if `cargo fmt` isn't installed for
the active toolchain.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `GIT_STORAGE_PATH` | `storage/repositories` | Root of bare repositories and push locks |
| `DATABASE_URL` | — | PostgreSQL DSN |
| `APP_URL` | `http://localhost:8000` | Base URL used by the framework |
| `APP_DEBUG` | `false` in production | Full error pages and traces |
| `LOG_FORMAT` | unset | `json` turns log lines (including the access log) into JSON |
| `SERVER_HOST` / `SERVER_PORT` | `127.0.0.1` / `8000` | Listen address of the built server |

See [`deployment.md`](deployment.md) for the full production environment, systemd example,
reverse-proxy notes, backups and monitoring, and [`upgrading.md`](upgrading.md) for upgrades.

## Manual HTTP acceptance check

With a running server, an account, and a personal access token:

```bash
git init && git branch -M main
git remote add origin http://127.0.0.1:8000/<user>/<repo>.git
git -c credential.helper='!f() { echo username=<user>; echo password=<token>; }; f' push -u origin main
git clone http://127.0.0.1:8000/<user>/<repo>.git clone
```

Git 2.26+ negotiates protocol v2 automatically; older clients can be forced with
`git -c protocol.version=2`.

## Database

Migrations in `database/migrations/`:

| Table | Notes |
| --- | --- |
| `users` | `username` (unique), `email` (unique), `is_admin`, `bio`, `suspended_at`, password hash |
| `personal_access_tokens` | `token_hash` (SHA-256 hex, unique), `token_prefix`, `last_used_at`, `expires_at` |
| `ssh_keys` | `fingerprint` (unique), `public_key`, `title`, `last_used_at` |
| `repositories` | `(owner_id, name)` unique, `visibility`, `default_branch`, `archived_at`, `pushed_at` |
| `repository_collaborators` | `(repository_id, user_id)` unique, `role` in `read/write/admin` |

Git state is not duplicated in the database: refs, objects and history live only in the bare
repository.
