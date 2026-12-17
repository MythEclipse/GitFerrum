# HTTP API

Base path: `/api`. Responses are JSON. Authentication for endpoints that need it is
`Authorization: Bearer <personal access token>` (a token created under Settings → Access tokens
starts with `gfr_`). Guests can read public data.

The current document is also served at `GET /api/openapi.json`.

| Method | Path | Auth | Returns |
| --- | --- | --- | --- |
| GET | `/api/version` | — | `{ "laravel": "<framework version>" }` |
| GET | `/api/user` | Bearer | The authenticated user: `user { id, username, name, bio, created_at }`, `email`, `is_admin` |
| GET | `/api/users/{username}` | — | Public profile of a user |
| GET | `/api/users/{username}/repositories` | — | The user's **public** repositories |
| GET | `/api/repositories/{owner}/{repository}` | optional | Repository metadata (`visibility`, `default_branch`, `archived`, `clone_url`, `web_url`, timestamps) |
| GET | `/api/repositories/{owner}/{repository}/branches` | optional | `{ default_branch, branches: [{ name, target }] }` |
| GET | `/api/repositories/{owner}/{repository}/tags` | optional | `{ tags: [{ name, target, peeled }] }` |
| GET | `/api/repositories/{owner}/{repository}/commits?reference=&page=` | optional | `{ commits, page, has_more }` (25 per page; `reference` defaults to the default branch) |
| GET | `/api/repositories/{owner}/{repository}/commits/{sha}/statuses` | optional | `{ sha, state, state_label, statuses: [{ context, state, state_label, description, target_url }] }` — the combined state (`pending` when nothing is reported) |
| POST | `/api/repositories/{owner}/{repository}/statuses/{sha}` | Bearer, write access | Report a status for one `context` of a commit: `state` (`pending`, `success`, `failure`, `error`), optional `description` and `target_url`; `sha` must be a full 40-character commit id in the repository. A new report for the same context replaces the old one |
| GET | `/api/repositories/{owner}/{repository}/packages` | optional | `{ packages: [{ name, versions: [{ version, filename, size_bytes, sha256, uploaded_at }] }] }` |
| PUT | `/api/repositories/{owner}/{repository}/packages/{package}/{version}?filename=` | Bearer, write access | Upload (or replace) one generic package version; the raw body is the file (≤ 50 MiB), `filename` defaults to `{package}-{version}.bin`; answers `{ name, version, filename, size_bytes, sha256 }` |
| GET | `/api/repositories/{owner}/{repository}/packages/{package}/{version}` | optional | The version's bytes as `application/octet-stream` with `Content-Disposition: attachment; filename="…"` |
| DELETE | `/api/repositories/{owner}/{repository}/packages/{package}/{version}` | Bearer, write access | Deletes one version and its stored bytes: `{ deleted, name, version }` |
| GET | `/api/repositories/{owner}/{repository}/runners` | Bearer, write access | List of runners: `{ runners: [{ id, name, token_prefix, last_seen_at }] }` |
| POST | `/api/repositories/{owner}/{repository}/actions/workflows/{workflow}/dispatches` | Bearer, write access | Start a manual workflow run from an external system: JSON body `{ "ref": "branch" }` (`ref` optional, defaults to the default branch). `workflow` is the workflow name or file name (`ci` or `ci.json`), case-insensitive, from the default branch; the workflow must include `manual` in its `on` events. Answers 201 `{ run_id, workflow, ref, sha, url }`; 401 without a token, 403 without write access, 404 for an unknown workflow, 422 for a branch or workflow validation failure |
| POST | `/api/repositories/{owner}/{repository}/runners` | Bearer, write access | Register a runner (`name` required, unique per repository): `{ id, name, token, token_prefix }` — the `gfn_…` token is shown once |
| DELETE | `/api/repositories/{owner}/{repository}/runners/{runner}` | Bearer, write access | Revoke a runner: `{ deleted: true }` |
| POST | `/api/runner/jobs/claim` | runner token | Claim the oldest queued job of the runner's repository: `{ job: { id, name, command, run_id, workflow_name, workflow_path, ref, sha, owner, repository } }`, or 204 when there is nothing queued |
| POST | `/api/runner/jobs/{job}/logs` | runner token | Append a build-log chunk (raw body, ≤ 64 KiB) to a job the runner owns and is running: `{ appended }` |
| POST | `/api/runner/jobs/{job}/complete` | runner token | Finish a running job with `{ "result": "success" \| "failure" }`; the last job sets the run status and records the workflow's commit status |
| POST | `/api/runner/jobs/{job}/artifacts/{name}?filename=` | runner token | Upload (or replace) a build artifact for the run of a job the runner owns and is running; raw body ≤ 50 MiB, `filename` defaults to `{name}.bin`; answers `{ name, filename, size_bytes, sha256 }` |
| GET | `/api/repositories/{owner}/{repository}/actions/runs/{run}/artifacts` | optional | `{ artifacts: [{ name, filename, size_bytes, sha256 }] }` |
| GET | `/api/repositories/{owner}/{repository}/actions/runs/{run}/artifacts/{name}` | optional | The artifact bytes with `Content-Disposition: attachment; filename="…"` |
| DELETE | `/api/repositories/{owner}/{repository}/actions/runs/{run}/artifacts/{name}` | Bearer, write access | Deletes an artifact and its bytes: `{ deleted, name }` |
| GET | `/api/crates/{owner}/{repository}/index/config.json` | optional | Cargo sparse registry config: `{ dl, api, auth-required }` (`auth-required` is true for private repositories) |
| GET | `/api/crates/{owner}/{repository}/index/{path}` | optional | Cargo sparse index file for one crate (crate name path like `he/ll/hello-crate`); one JSON line per version with `name`, `vers`, `deps`, `cksum`, `features`, `yanked`, `links`, `v` |
| PUT | `/api/crates/{owner}/{repository}/api/v1/crates/new` | token, write access | `cargo publish` body (LE u32 metadata length, JSON metadata, LE u32 crate length, `.crate` bytes); answers `{ warnings: { invalid_categories, invalid_badges, other } }` or cargo-style `{ errors: [{ detail }] }` |
| GET | `/api/crates/{owner}/{repository}/crates/{crate}/{version}/download` | optional | The stored `.crate` bytes |
| GET | `/api/npm/{owner}/{repository}/{package}` | optional | npm packument: `{ _id, name, "dist-tags": { latest }, versions: { version: { …metadata, dist: { tarball, shasum, integrity } } } }` |
| PUT | `/api/npm/{owner}/{repository}/{package}` | Bearer, write access | `npm publish` document (`versions` metadata plus `_attachments` with the base64 `.tgz`); verifies the declared shasum, refuses duplicate versions; answers 201 `{ ok: true }` |
| GET | `/api/npm/{owner}/{repository}/{package}/-/{filename}` | optional | The stored tarball bytes (`application/octet-stream`) |
| GET | `/api/composer/{owner}/{repository}/packages.json` | optional | Composer v2 root: `{ packages: {}, "metadata-url": "…/p2/%package%", "available-packages": [names] }` |
| GET | `/api/composer/{owner}/{repository}/p2/{vendor}/{package}` | optional | `{ packages: { "vendor/package": [ { name, version, …metadata, dist: { url, type: "zip", shasum } } ] } }` |
| PUT | `/api/composer/{owner}/{repository}/{vendor}/{package}` | Bearer, write access | Publish one version: JSON with `version`, base64 zip in `dist`, optional `shasum` (verified sha1) and Composer metadata fields; duplicate versions, bad names/base64 and >50 MiB uploads refused; answers 201 `{ ok: true }` |
| GET | `/api/composer/{owner}/{repository}/dists/{vendor}/{package}/{version}` | optional | The stored dist zip bytes (`application/zip`) |
| GET | `/v2/` | — | Container registry (Docker Registry HTTP API v2) version check: `{}` with `Docker-Distribution-API-Version: registry/2.0` |
| GET | `/v2/{owner}/{repository}/blobs/{digest}` | optional | Blob bytes by `sha256:<hex>` digest with `Docker-Content-Digest` |
| POST | `/v2/{owner}/{repository}/blobs/uploads/` | Basic token, write access | Starts an upload: 202 with `Location`, `Docker-Upload-UUID`, `Range` |
| PATCH | `/v2/{owner}/{repository}/blobs/uploads/{token}` | Basic token, write access | Appends bytes to the upload, answering 202 with the new `Range` |
| PUT | `/v2/{owner}/{repository}/blobs/uploads/{token}?digest=sha256:…` | Basic token, write access | Appends the tail, verifies the digest and stores the blob: 201 with `Location` and `Docker-Content-Digest` |
| GET | `/v2/{owner}/{repository}/manifests/{reference}` | optional | Manifest JSON by tag or digest, with its media type and `Docker-Content-Digest` |
| PUT | `/v2/{owner}/{repository}/manifests/{reference}` | Basic token, write access | Stores a JSON manifest under its sha256 digest and moves the tag (unless reference is a digest): 201 |
| GET | `/v2/{owner}/{repository}/tags/list` | optional | `{ name: "owner/repo", tags: [names] }` |
| GET | `/api/openapi.json` | — | OpenAPI 3.1 document of the endpoints above |

Private repositories answer `404` to callers without access (authenticated as a collaborator or
owner with a Bearer token). A missing or invalid token on `/api/user` is `401` with
`{ "message": "Unauthenticated." }`.

Git Smart HTTP endpoints are documented in [`git-engine.md`](git-engine.md).
