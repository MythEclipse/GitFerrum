# Upgrading

GitFerrum is deployed as one binary, its frontend build, the PostgreSQL database and the
storage directory (`GIT_STORAGE_PATH`). Upgrades are in-place: build the new binary, run the
migrations that ship inside it, restart the service.

## Supported versions

Every commit on `main` upgrades in place from the previous one: migrations are additive (new
tables, new nullable columns, widened check constraints) and the on-disk layout of bare
repositories (`users/{owner_id}/{repo_id}.git`), locks and LFS objects
(`lfs/{repo_id}/xx/{oid}`) is unchanged between versions. There is no separate schema
migration tool for storage — a new build reads the same directories.

## Before upgrading

1. Record the running version (`git rev-parse HEAD` of the deployed tree, or the `version` in
   `Cargo.toml`).
2. Take a database dump: `pg_dump --format=custom "$DATABASE_URL" > before-upgrade.dump`.
3. Take and verify a file-level backup of the repositories and LFS objects:

   ```bash
   ./GitFerrum backup:create /srv/backups/pre-upgrade
   ./GitFerrum backup:verify /srv/backups/pre-upgrade
   ```

4. Keep the previous binary (`cp GitFerrum GitFerrum.previous`) and the previous frontend
   build (`public/build`) so you can roll back without rebuilding.

## Upgrade steps

```bash
git pull                                 # or unpack the new release next to the old one
cargo build --release                    # -> target/release/GitFerrum
npm ci && npm run build                  # -> public/build/
./target/release/GitFerrum migrate --force
sudo systemctl restart gitferrum         # replace the binary and restart the service
```

Run `migrate --force` before the new build starts serving requests, and from only one
instance when several run behind a proxy. Replace the binary on disk before restarting so the
service picks up the new build; restart any queue worker too if you run one.

## What migrations can do

- Create new tables and add nullable columns (the usual case).
- Widen `CHECK`/`ENUM` constraints on PostgreSQL and MySQL/MariaDB, for example the
  notification `kind` constraint when `mention` and `review_requested` were added. On SQLite
  those widenings are a no-op — the project deploys on PostgreSQL.
- No migration in this repository drops or rewrites user data. If a future one does, it will
  say so in its name and in the release notes; read the migration before running it on a
  production database.

## Post-upgrade checks

1. `GET /up` returns 200.
2. Sign in, open a repository, and clone/push with a personal access token.
3. `./GitFerrum integrity:check` reports every repository clean.
4. `GET /metrics` moves its counters (`gitferrum_http_requests_total` grows as you browse).
5. Take a fresh backup and `backup:verify` it.

## Rolling back

1. Stop the service.
2. Restore the previous binary and frontend build (`GitFerrum.previous`, `public/build`).
3. If the new version already ran migrations, restore the database from `before-upgrade.dump`
   (`pg_restore --clean --if-exists -d "$DATABASE_URL" before-upgrade.dump`). Schema changes
   are forward-only, so an old binary must not run against a migrated schema from a newer
   version without this restore.
4. Storage only needs restoring if it was damaged: `./GitFerrum backup:restore
   /srv/backups/pre-upgrade` verifies the manifest and copies back missing or changed files,
   refusing to overwrite a differing destination file.
5. Start the service and repeat the post-upgrade checks (`/up`, `integrity:check`, a clone).

Data created by the newer version after its migrations (new repositories, issues, …) is lost
when the database dump is restored; roll back to the previous version only when that is
acceptable.
