# Security

## Authentication

- Passwords are hashed by the framework (`hash::make` / `hash::check`, bcrypt with
  `BCRYPT_ROUNDS`).
- Sessions use the framework's session guard; logging in and out rotates the session.
- Personal access tokens: 256 bits of randomness, `gfr_` prefix. Only the SHA-256 hash is
  stored; the plaintext is flashed once at creation. Using a token records `last_used_at`.
- Git HTTP Basic auth accepts a personal access token or the account password.
- Suspended accounts (`suspended_at`) cannot log in, authenticate with tokens, or keep any
  repository role.
- Login is throttled: 5 attempts per minute per email + IP; successful logins clear the limit.
- Registration rejects reserved usernames (`settings`, `login`, `register`, `dashboard`,
  `admin`, `api`, ...) that could shadow top-level routes.

## Authorization

- Repository access is role-based (`Read < Write < Admin < Owner`), with public repositories
  granting `Read` to everyone.
- Private repositories and their pages/API answer `404` when the caller has no access, so they
  aren't disclosed.
- Repository settings, collaborators, archive, and delete require `Admin` or `Owner`.
- `Admin`-level pages check the role on the server for every request.
- Git push requires `Write` on an unarchived repository; `403` otherwise, `401` for guests.
- A personal access token can only revoke/be used for its own user; deleting another user's
  token or SSH key answers `404`.
- API responses never include password hashes (`#[serde(skip)]` on the model).

## CSRF / web

- The `web` middleware group keeps the framework's CSRF protection; Inertia sends the
  `XSRF-TOKEN` cookie back as `X-XSRF-TOKEN`.
Git routes are outside that group on purpose (git clients have no session or token) and use
  Basic auth instead.

## Git-specific

- Ref names pushed must be under `refs/heads/` or `refs/tags/` and pass Git's reference naming
  validation; `HEAD` and arbitrary refs can't be pushed.
- Branch updates must be fast-forwards (checked with `is_ancestor`), and branch targets must be
  commits.
- Pushes take a per-repository lock; ref updates use compare-and-swap (`PreviousValue`), so
  stale commands are rejected.
- Paths coming from the browser are normalized; `..`, backslashes, NUL, leading `/`, and
  overlong paths are rejected before any tree lookup.
- Paths on disk derive from database ids only.
- `raw` never renders HTML/SVG with an executable content type: text is `text/plain`, binary is
  `application/octet-stream` with `Content-Disposition: attachment`.
- README Markdown is rendered server-side with `pulldown-cmark`; raw HTML events are dropped,
  and link/image targets with a scheme other than `http(s)`, `mailto`, or relative paths are
  replaced with `#`.

## Webhooks

- Webhook URLs must be `http://` or `https://` with no whitespace; only administrators manage
  them.
- When a secret is configured the request carries `X-GitFerrum-Signature-256: sha256=<hex>`,
  the HMAC-SHA256 of the exact body bytes; receivers should verify it before acting.
- Deliveries run inline with a 5 second timeout; request/response content is recorded in
  `webhook_deliveries` (response bodies are stored truncated to 2,000 bytes; the attempt count
  limits `webhooks:retry` to failed deliveries of active hooks and a cap per delivery).

## Transport and limits

- Git request bodies are capped at 256 MB and timed out after 300 s; gzip bodies are decoded
  with `flate2`.
- Response headers include `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff`
  (framework defaults).
- Set `APP_DEBUG=false` in production.

## Git LFS

- LFS endpoints live outside the session/CSRF middleware and authenticate with the same HTTP
  Basic credentials as Git (token or password), with the same read/write role checks and
  archived-repository refusal for uploads.
- Oids are validated (64 lowercase hex) and the uploaded bytes must hash to the oid; the verify
  endpoint re-checks the stored file's sha256 and declared size. Object paths are built from
  the validated oid only.
- Request bodies are capped at 512 MB for uploads (1 MB for batch requests); downloads are
  served as `application/octet-stream`.

## Organizations

- Creating an organization needs a session; the derived slug must be free among organizations
  and among usernames, so an organization page cannot shadow a user path.
- Only owners may edit, delete, add members, change roles or remove other members; non-owners
  get 403. Any member may remove themselves (leave). The last owner cannot be demoted or removed
  (422); deleting the organization removes all memberships through the cascade.
- Member role changes and removals are audited (`organization.member_*`).

## Organization repositories

- The first URL segment resolves to a user when a username matches, otherwise to an
  organization slug; registration rejects usernames that equal an existing organization slug and
  organization creation rejects slugs that match a username, so the two namespaces cannot shadow
  each other.
- Organization owners hold an `Admin` role on every repository of their organization
  (settings, collaborators, deletion), derived centrally in `Repository::role_for` and therefore
  shared by web pages, API and Git transport. Plain organization members get no implicit access
  to private organization repositories; grants go through repository collaborators.
- Only organization owners create organization repositories (403 otherwise). Renaming checks
  duplicate names inside the organization. An organization that still has repositories cannot be
  deleted. Personal repository names are kept unique by application checks (the original
  (owner_id, name) unique index was replaced so both owner kinds can share a name).

### Transferring into an organization

- Only the signed-in user owner of a personal repository (the `Owner` role) may transfer it;
  organization repositories derive `Admin` for organization owners, never `Owner`, so they
  cannot be moved to a user through the transfer endpoint.
- Transferring to an organization asks for exactly one target (username or organization slug),
  requires the caller to be an owner of that organization (403 otherwise), refuses names already
  used inside the organization and leaves the storage namespace unchanged.

## Organization invitations

- Only organization owners send and revoke invitations (403 otherwise); invitations target an
  existing user who is not a member yet, with a role of `member` or `owner`, and one pending
  invitation per user and organization.
- Accept and decline are limited to the invitee: any other account gets a 404 so invitations
  aren't disclosed. Accepting creates the membership with the invited role (skipping if the user
  already joined some other way) and removes the invitation; declining just removes it.
- Organization invitations are pending rows only — no e-mail is sent; the invitee sees them on
  `/organizations`.

## Commit statuses and required checks

- Reporting a status needs a Bearer token whose user has write access to a non-archived
  repository (401 without a token, 403 for read-only users and archived repositories); the sha
  must be a full 40-character commit id that exists in the repository. Reads follow the normal
  repository visibility rules (private repositories answer 404 to callers who can't read them).
- Required status checks are configured per branch protection rule and stored as contexts; a
  merge requires a `success` status for every required context on the head commit of the source
  branch, checked again at merge time before references are updated. Missing and non-successful
  contexts both block the merge.

## Workflows and runners

- The application never executes repository code. Jobs are queued and handed to external
  runners; what a runner is allowed to do, and the CPU, memory, disk, time and network limits it
  runs under, are enforced by the runner environment the operator controls, kept separate from
  the application and its database credentials.
- Runner registration, listing and revocation need a user token with write access to the
  repository (401 without a token, 403 for read-only users). Registering returns the runner
  token once; only its SHA-256 hash is stored. Runner tokens carry the `gfn_` prefix and are
  accepted only on the runner agent endpoints (`/api/runner/jobs/…`); user tokens are not
  accepted there and runner tokens are not accepted as user tokens.
- A runner can only claim jobs of its own repository, post logs for or complete jobs it claimed
  while they are running (404 for jobs claimed by another runner or belonging to another
  repository, 409 when a job is no longer running). Cancelling a run marks queued jobs
  cancelled so no runner claims them; results of already-claimed jobs do not change the run.
- Artifacts are uploaded by the runner that claimed a running job (runner token; 404 for jobs
  of other runners, 409 once the job finished), stored under the workflow-artifacts storage
  directory keyed by sha256 with a temporary file and rename, capped at 50 MiB with strict
  name/filename validation. Listing and downloading follow repository visibility; deleting
  needs a user token with write access.
- Push-triggered runs start after a successful receive-pack for each pushed branch ref whose
  head resolves, for definitions on the default branch whose `on` lists `push`; the run is
  attributed to the authenticated pusher and only write-access pushes can reach that point.
  Manual runs require `manual` in `on` (silently refused otherwise).
- Scheduled runs are created by `workflows:run-due` (run from the scheduler each minute) only for
  non-archived repositories whose definition lists `schedule` with a valid cron expression
  matching the current UTC minute; at most one run per repository, workflow and minute exists so
  a repeated invocation never duplicates them, and the run has no actor.
- When a run finishes the workflow's combined result is recorded as a commit status named after
  the workflow, which can then satisfy required status checks on protected branches.

## Cargo registry

- `cargo publish` (PUT `api/v1/crates/new`) needs a personal access token with write access to a
  non-archived repository; the token may be sent raw (`Authorization: <token>`, as cargo does)
  or as a Bearer token. Read-only tokens get 403, missing tokens 401.
- Crate names and versions are validated against strict character sets before use in storage
  paths; the `.crate` bytes are stored by sha256 checksum under the registry directory and
  duplicate versions are refused.
- Public registries answer index files and downloads to anyone who can read the repository;
  private repositories advertise `auth-required: true` in `config.json` (which stays readable)
  and answer index files and downloads only to a token with read access.

## npm registry

- `npm publish` (PUT `/{package}`) needs a Bearer token with write access to a non-archived
  repository; read-only tokens get 403, missing tokens 401. Names and versions are validated
  before use in storage paths, the base64 tarball size is capped like other uploads and its
  declared shasum must match the decoded bytes.
- Packument reads and tarball downloads follow repository visibility; private repositories
  answer only to a token with read access.

## Packages

- Uploading and deleting a package version need a Bearer token with write access to a
  non-archived repository (401 without a token, 403 for read-only users or archived
  repositories); listing and downloading follow repository visibility (private repositories
  answer 404 to callers who can't read them).
- Names, versions and filenames are validated against strict character sets before they are
  used in storage paths or response headers; stored files are named by the sha256 of their
  bytes, writes go through a temporary file and rename, and the body size is capped at 50 MiB
  (plus a 64 MiB request body limit on the route).

## Site settings

- Both admin settings pages require an admin account (403 for everyone else, guests are sent to
  the login page); changing the switches is audited as `settings.updated`.
- The optional per-repository storage quota is checked on every `git-receive-pack` request before
  the request body is read: when the repository directory is at or above the limit the push is
  refused with 413, so a client cannot grow a repository past the quota by pushing; the limit
  itself is capped at 1048576 MiB.
- Maintenance mode is a global middleware that reads the setting on each request and answers
  503 to everything except `/up`, `/metrics`, `/login`, `/logout`, `/admin` and built assets;
  administrators can therefore always reach `/admin/settings` after signing in and turn it off.
- With registration closed the registration endpoint rejects new accounts with a validation
  error before any user row is created, `/register` redirects to `/login`, and a first-time
  social sign-in does not create an account (existing accounts still sign in).

## Admin token management

- `/admin/tokens` is admin-only; revoking a token deletes the hash row immediately so the token
  stops authenticating Git, API, registry and runner-setup requests, and the audit entry records
  only the token name, prefix and owner.

## Review thread resolution

- Resolving or reopening an inline review thread (`POST`/`DELETE …/inline-comments/{comment}/resolve`)
  requires a signed-in user with write access or the pull request author; everyone else gets 403
  (guests are sent to the login page) and archived repositories refuse both actions.

## Password reset

- Reset tokens are 32 random bytes from the OS RNG, emailed as hex; only their sha256 is stored,
  with a 60 minute expiry, and the email is sent only when the address belongs to an account
  (the response is identical either way, so the form does not reveal registered emails).
- A reset requires the token, the matching account email and a confirmed new password; consumed,
  expired, unknown or mis-matched tokens all answer one "invalid or has expired" error. A
  successful reset replaces the password hash and deletes every reset token of the user.
- `POST /forgot-password` allows 5 requests per minute and `POST /reset-password` 10 per minute
  in a `password-reset` throttle bucket.

## Email verification

- Verification tokens are 32 random bytes (OS RNG), emailed as hex with a 24 hour expiry; only
  their sha256 is stored. Requesting a fresh link replaces earlier tokens for that user.
  Requests are signed-in only and throttled to 5 per minute.
- Opening a valid link sets `email_verified_at` and deletes all verification tokens of the user;
  invalid, consumed or expired links change nothing and redirect to `/login` with a message.

## Two-factor authentication

- Enabling stores a 20-byte random base32 secret on the user row; signing in with it confirmed turns
  the password step into a pending login (`two_factor_user_id` in the session) that only a valid
  current TOTP code completes. Codes are checked for the current 30 second step and one step either
  side; wrong codes answer a validation error and sign nobody in.
- Disabling requires the account password (`current_password`). The TOTP secret is stored in
  `users.two_factor_secret` and skipped from serialization, but it is not encrypted at rest; protect
  the database accordingly. Eight single-use recovery codes are generated on confirmation and
  stored hashed (sha256); a non-6-digit value at the challenge is matched against unused codes and
  spends the matched one, so a recovery code works once. "Remember this device" is not implemented.

## Avatars

- `avatar_url` on a profile must start with `http://` or `https://` and be at most 500 characters;
  anything else is refused with a validation error. The URL is rendered as an image source by
  the browser (no server-side fetch), and empty values clear it.

## OAuth sign-in

- Providers are only offered when their client id/secret environment variables are set; the
  framework module verifies the OAuth state stored in the session and rejects mismatched
  callbacks with 403 and provider errors with 502.
- Accounts are linked by provider id first and only then by a provider-verified email. Linking an
  existing account whose email was never verified clears its password and marks the email
  verified, so a pre-registered password cannot be used against the real owner. Unverified
  profiles never create or link an account.
- Signed-in social accounts still pass the two-factor challenge when TOTP is confirmed.

## Repository import

- `repo:import` is a console-only command (operator access to the host): the source path is read
  as a bare Git repository with gix before any row is created, the name is validated and must be
  unused for the owner, and a failed copy removes the newly created repository row.

## Upload-pack protocol v1

- Clients that do not send `Git-Protocol: version=2` get the v0/v1 advertisement and a want/have
  fetch handler; wants must name objects that exist in the repository, haves that do not exist
  are ignored, and the pack is generated by the same reachability code as v2. The v1 path keeps
  the same read authorization check as v2.

## Repacking

- `repo:repack` is console-only: it reads loose object files, writes non-delta pack entries with
  a checksummed v2 index, re-opens the repository and verifies every packed object resolves
  before deleting the loose files; a verification failure leaves the loose files in place.

## Mirroring

- Mirror configuration, sync and removal go through `Repository::find_administered` (repository
  administrators only). A local source path must open as a bare Git repository in the server's
  filesystem; only administrators who already control the repository can point it at a path, and
  a failed sync stores the error on the row without changing refs (objects already copied are
  content-addressed and harmless). Writes to local paths remain an operator-trust boundary like
  `repo:import`.
- A remote source is restricted to `https://`, `http://`, `ssh://`, `file://` and `git@host:path`
  URLs: no whitespace or control characters, and no other transport (so `ext::`, `-c`-style option
  injection and local command helpers cannot be selected). The URL is passed to `git fetch` as an
  argument after `--git-dir`, never through a shell, with `GIT_TERMINAL_PROMPT=0` so a private
  source without credentials fails instead of hanging on a prompt.
- `mirrors:sync` is console-only (cron/scheduler): it takes the per-repository lock, syncs every
  mirror row, records `last_synced_at` or `last_error`, updates `default_branch` when the source
  reports a different one, and audits each sync as the system actor.

## Deploy keys

- Adding and removing a deploy key goes through `Repository::find_administered`: outsiders and
  non-admin collaborators get the same 404/403 as other admin-only repository endpoints.
- Public keys use the same parser as account SSH keys (single line, supported type, key material
  shape, SHA-256 fingerprint), private keys are rejected, and a fingerprint already registered as
  a deploy key is refused.

## Account deletion

- Deletion needs the current password (when one is set) and the exact username; accounts that
  own repositories or are the last owner of an organization are refused so no repository or
  organization is orphaned.
- Credentials (password hash, OAuth link, 2FA secret, recovery codes, personal access tokens,
  SSH keys, verification and reset tokens) are cleared, so old tokens, Git credentials, API
  bearer tokens, OAuth logins and password logins stop working immediately.
- A session middleware signs out any active session whose user row is deleted; the anonymized
  username profile answers 404; authored content remains attributed to "Deleted user".

## Teams

- Creating teams, deleting them and granting/revoking team repository access require the
  organization owner role (403 otherwise). Team maintainers and organization owners manage team
  membership and team details; a plain member may only remove themselves from a team.
- Team members must be members of the organization; duplicates and unknown usernames are
  rejected. Adding an existing grant updates its role.
- Grants accept only repositories owned by the organization (`read`, `write`, `admin`).
  `Repository::role_for` takes the highest of the collaborator role and every team grant, so
  team access works the same across web pages, API and Git transport; revoked grants and team
  memberships remove access immediately, and removing an organization member drops their team
  memberships in that organization.

## Inline review comments

- Posting needs a session; the repository must not be archived (403) and the pull request must
  be open (422). The `path` must match a changed file of the pull request diff and `line` must
  be a new-side line number inside one of its hunks (422 otherwise), so comments cannot be
  anchored to arbitrary files or lines.
- Deleting is allowed for the comment author or for users with write access on the repository
  (403 otherwise); a comment id from another pull request is a 404.
- Bodies render through the same Markdown/mention pipeline as other comments, and mention
  notifications are sent to resolvable usernames (never to the acting user).

## Rate limiting

The framework's `Throttle` middleware guards the abuse-prone entry points; counters live in the
cache store (the database store by default, so limits are shared across app instances):

- `POST /login` and `POST /register` share the `auth` bucket: 10 requests per minute per client
  (per user id for signed-in users, per IP for guests) — brute-force protection for credentials.
- Every `/api` route sits in the `api` bucket: 60 requests per minute per client.
- Git Smart HTTP and LFS routes (`info/refs`, `git-upload-pack`, `git-receive-pack`, LFS
  batch/upload/download/verify) share the `git-http` bucket: 120 requests per minute per client
  (a clone or push is two requests). `/up` and `/metrics` are not throttled.

Over the limit Laravel answers `429 Too Many Requests` with `x-ratelimit-*` headers. Behind a
reverse proxy, configure trusted proxies so guest limits key on the real client IP.

## Reactions

- Reacting needs a session (guests get the auth failure) and read access to the repository;
  archived repositories reject reactions with 403.
- The request names a target type and id; the handler checks that the target belongs to the
  repository in the URL (issue, issue comment through its issue, pull request, pull request
  comment through its pull request) and answers 404 otherwise. Unknown reaction names or target
  types are validation errors. The unique index on (user, target, reaction) keeps one reaction
  per user and target.

## Activity feeds

- Both feeds first compute the set of repositories the viewer may see: every public repository
  plus the ones they own or collaborate on. Events are then read only from that set, so a
  private repository's activity can never appear on another user's dashboard or profile.
- A profile feed shows the profile owner's public actions; the repository list still follows
  the viewer's access (the owner sees their private repositories there, guests don't).
- Draft releases are excluded from feeds.

## Discussions

- Read access follows repository visibility (`Access::load`): private discussions 404 for
  outsiders. Starting threads and replying need a session (guests are redirected to login) and
  a non-archived repository.
- Editing or deleting a thread needs its author or write access; deleting a reply needs the
  reply author or write access. Reply deletion checks the reply belongs to the discussion in
  the URL, and deletions of threads are audited.

## Wiki

- Reading the wiki follows repository visibility (`Access::load`), so guests see pages of
  public repositories and never those of private ones.
- Creating, editing and deleting require write access on a non-archived repository (403 for
  readers, the login redirect for guests on the write routes). Page bodies are sanitized by
  the shared Markdown renderer; deletions are recorded in the audit log.

## Reviewer requests

- Asking for or removing reviewers needs the pull request author or write access; guests get
  the auth failure, other users 403. Only open pull requests accept requests, the pull request
  author and unknown usernames are rejected, and a duplicate request is a validation error.
- The request is recorded in the audit log (`pull_request.reviewer_requested`) and notifies
  only the requested user.

## Mentions and references

- Mention and reference links are only created for usernames and issue/PR numbers that exist in
  the database, and their hrefs are built from stored usernames and ids (never from the raw
  text). The Markdown renderer keeps dropping raw HTML and neutralizing unsafe URL schemes, so
  linked text stays sanitized.
- Notifications for mentions are created server-side (`notifications::send_mentions`) for at
  most one row per mentioned user, never for the acting user.

## Metrics

- `GET /metrics` is unauthenticated by design (a scraper needs no session). It exposes only
  process counters and the start time — no paths, usernames or other per-request data. Restrict
  it at the reverse proxy if the deployment shouldn't publish it.
- The access log line written by the global middleware carries method, path, status and
  duration; it never includes headers, cookies or request bodies.

## Administration and audit

- `/admin*` routes check `users.is_admin` on the server; every other signed-in user gets 403
  and guests are sent to login.
- Admins can suspend accounts (suspended users fail login with "This account has been
  suspended."), promote/demote admins, and delete any repository with its Git storage. An admin
  can't suspend or demote themselves, so the site can't lock itself out through the UI.
- `audit_logs` records actor, action key and summary for user suspend/unsuspend/promote/demote,
  repository delete/rename/transfer, and branch-protection and webhook changes. The actor is
  nulled (row kept) when the account is deleted.

## SSH transport

- `ssh:serve` authenticates with public keys only: the presented key's SHA-256 fingerprint must
  match a registered account SSH key (suspended and deleted accounts are rejected) or a
  repository deploy key. No password, none, or keyboard-interactive authentication is accepted.
- The exec command is parsed strictly: only `git-upload-pack '<owner>/<repo>.git'` and
  `git-receive-pack '<owner>/<repo>.git'` are accepted; account keys get the same read/write
  checks as HTTP, deploy keys only reach the one repository they are attached to and may push
  only when the deploy key is marked read/write. Shell requests and unknown commands fail.
- SSH pushes run the same receive-pack path as HTTP: repository lock, branch-protection rules
  (deploy keys never bypass restrict-pushes), storage quota, fast-forward checks, push webhooks
  and push-triggered workflows. Pushes to archived repositories are refused.
- The packfile of a push is read from the SSH channel and its length determined by walking the
  pack header and entries (decompressing each into a sink), so the same size limits as HTTP
  apply (64 MiB body cap is not enforced on SSH streams; the repository quota still is).
- The server needs the application context to look up keys and repositories; it runs from the
  `ssh:serve` console command (or `laravel::task::spawn`), so database access stays in the same
  runtime as the application.

## Container registry

- Docker clients authenticate with HTTP Basic (`username:<personal access token>`); a missing or
  invalid token answers 401 with a `WWW-Authenticate: Basic` challenge, anonymous callers may
  only read public repositories, and blob upload, upload completion and manifest PUT require
  write access on a non-archived repository.
- Uploaded blob bytes are accepted only when their sha256 equals the requested digest; manifests
  must be JSON and, when pushed by digest reference, must hash to that digest. Upload sessions
  belong to the repository that started them.

## Composer registry

- `PUT` publish requires a Bearer token with write access on a non-archived repository; the
  package name is a strict lowercase `vendor/package`, versions are validated, a declared shasum
  must equal the sha1 of the uploaded zip, duplicate versions are refused and the zip size is
  capped. Private repositories answer metadata and dist downloads only to read-token callers.

## Known gaps

- Admin actions outside audit_logs coverage (token creation, collaborator changes) are not
  audited yet.
- Repository storage is local disk only; choose a filesystem with appropriate permissions and
  backups.
- The independent security audit in PLAN Phase 7 is outside agent scope.

## Bundled runner

- `runner:work` is meant to run as a separate unprivileged OS user, never inside the web
  process. It checks out the job commit with its runner token (the Git HTTP transport accepts a
  runner bearer token as read-only access to that runner's one repository) and runs the job's
  `run` command inside bubblewrap: read-only `/` bind, only the checkout directory writable,
  fresh `/tmp` and `/proc`, scrubbed environment (PATH/HOME/CI plus job metadata only), and
  `--unshare-net` when `--no-network` is passed. `--no-sandbox` disables isolation and is for
  local development only; if bubblewrap is missing the command refuses to run unless
  `--no-sandbox` is given.
- Workflow job commands are plain text in the workflow file (at most 4,000 characters) and are
  stored on the queued job so any runner claiming it sees the same command.
