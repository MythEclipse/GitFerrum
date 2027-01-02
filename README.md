<p><img src="public/logo-mark.png" alt="GitFerrum" width="64" height="64"></p>

# GitFerrum

Self-hosted Git forge built as one [Laravel for Rust](https://laravel.com/rust) application:
Inertia/React web UI, a JSON API, Git Smart HTTP and an SSH Git transport on the same server, with
[gitoxide](https://github.com/GitoxideLabs/gitoxide) (`gix`) as the Git engine.

**Live:** <https://git.imrnes.team>

## What works today (Phases 0–6; the remaining PLAN.md items are listed under "Not implemented yet")

- **Accounts**: register, log in/out, profile settings, password change, suspended accounts
  refused. Usernames are lowercase ASCII and reserved names are blocked.
- **Account deletion**: `DELETE /settings/account` (Settings danger zone) requires the current
  password when the account has one and typing the username; owners of repositories and last
  owners of organizations must hand them over first. The row is anonymized (`deleted-user-{id}`,
  invalid email, name "Deleted user", no password/provider/avatar/2FA) so authored issues, pull
  requests and comments stay as "Deleted user"; tokens, SSH keys, recovery codes, verification
  and reset tokens, notifications, collaborators, stars, watches, follows, reactions, team and
  organization memberships and reviewer assignments are removed. Open sessions are signed out by
  a web middleware, the old profile is 404, and the old email can no longer log in.
- **Personal access tokens**: create, list, revoke; shown once, stored as SHA-256. Used as the
  password for Git over HTTP and as Bearer tokens for the API.
- **SSH Git transport (clone/fetch/push)**: `ssh:serve [--bind 127.0.0.1:2222] [--host-key storage/ssh_host_ed25519_key]`
  runs a russh server: `ssh://git@host:2222/{owner}/{repo}.git`. Public-key authentication matches
  the SHA-256 fingerprint against registered account SSH keys (`last_used_at` is updated) or a
  repository deploy key. The exec request accepts only `git-upload-pack '<owner>/<repo>.git'` and
  `git-receive-pack '<owner>/<repo>.git'` (quoted or bare, `.git` optional); account keys get the
  same read/write checks as HTTP, deploy keys reach their attached repository and only push when
  the deploy key allows writes. Upload-pack serves the v0/v1 advertisement without the HTTP
  service line and the want/have negotiation (ACK/NAK per batch, side-band-64k pack on done).
  Receive-pack advertises report-status/delete-refs/side-band-64k, collects the command list and
  detects a complete packfile by walking its entries, then runs the same push path as HTTP with
  the repository lock, branch-protection policy (account admins bypass restrict-push rules;
  deploy keys never count as admins), storage quota check, fast-forward checks, `pushed_at`,
  push webhooks and push-triggered workflows. Shell requests and other commands are refused with
  a channel failure. Requires an OpenSSH host key (`ssh-keygen -t ed25519 -f
  storage/ssh_host_ed25519_key`).
- **SSH keys**: register, validate (ed25519, RSA ≥ 2048, ECDSA, security-key types), SHA-256
  fingerprint, duplicate rejection, revoke. Registered keys and repository deploy keys authenticate the
  SSH transport (clone, fetch and push).
- **Mirroring**: repository administrators can point a repository at a local bare Git repository
  path (Settings → Mirroring) and click Sync now. A sync copies missing loose objects and pack
  files from the source, points every `refs/heads/*` and `refs/tags/*` at the source ids (so
  force-updates are mirrored), deletes target branches/tags that no longer exist upstream, and
  moves `HEAD` to the first source branch when the current default branch disappeared. The last
  sync time and last error are shown in settings; the source path must open as a bare repository
  and every save/sync/removal is audited (`repository.mirror_updated`, `repository.mirrored`,
  `repository.mirror_removed`).
- **Deploy keys**: repository administrators attach SSH public keys to one repository (title,
  read-only or read/write) from the repository settings page; keys are validated the same way as
  account SSH keys, fingerprints are unique across deploy keys, private keys are refused, and
  keys can be removed. Deploy keys authenticate Git access over SSH for their one repository;
  read-only deploy keys can clone and fetch, read/write deploy keys can also push.
- **Repositories**: create (initializes a bare repository), list on the dashboard, public
  profile pages, settings (description, visibility, default branch, archive), collaborators
  (`read` / `write` / `admin`), delete. Private repositories are invisible (`404`) to
  non-collaborators.
- **Git Smart HTTP** (see [`docs/git-engine.md`](docs/git-engine.md)):
  - `GET /{owner}/{repo}.git/info/refs?service=git-upload-pack|git-receive-pack`
  - `POST /{owner}/{repo}.git/git-upload-pack` (protocol v2: `ls-refs`, `fetch` with haves,
    `done`, `include-tag`, side-band pack; also protocol v0/v1: `want`/`have` negotiation with
    `thin-pack`, `side-band-64k`, `ofs-delta`, `ACK`/`NAK` lines and a side-band-64k pack when the
    client does not send the `Git-Protocol: version=2` header)
  - `POST /{owner}/{repo}.git/git-receive-pack` (pack indexing, ref create/update/delete,
    fast-forward and stale-value checks, status report, per-repository lock)
  - HTTP Basic auth with a personal access token or password; `401` challenge, `403` for
    authenticated non-writers, `404` for hidden repositories; archived repositories refuse
    pushes.
- **Code browser**: repository overview with rendered README, tree and file browsing at any
  branch/tag/commit, raw file download, commit history with pagination, commit detail with
  unified diff, file history, blame, branches, tags.
- **Issues** (first slice of Phase 4): per-repository issues numbered from `#1`, open/closed
  state with comments, labels (six-digit hex colours, unique names), milestones (due date,
  closed state, issue counts), assignees limited to the owner and collaborators, list filters
  by state / label / assignee with pagination. Anyone signed in can open an issue; the author
  or a writer edits and closes it; admins delete it; archived repositories are read-only.
  Issue and comment bodies render Markdown with raw HTML dropped. Issue templates are read
  from `.github/ISSUE_TEMPLATE/*.md` on the repository's default branch: optional `---` front
  matter supplies `name` and `title`, the rest of the file is the body, and the new-issue form
  lists them in a Template picker that fills the title (when given) and the body. The file stem
  is the template id; files without front matter use the stem as their name.
- **Pull requests** (second slice of Phase 4): open a request to merge one branch into
  another (one open request per branch pair), see the commits it adds, a three-way diff
  (merge-base..source) and a mergeability verdict (fast-forward, mergeable, conflicting with
  the conflicting paths, up to date, unrelated histories). Discussion comments, edit, close,
  reopen, admin delete. Merge runs under the repository lock: fast-forward, a two-parent merge
  commit, a squash commit, or a rebase merge (each source commit replayed on the target keeping
  its author and message, one parent each); the target ref is updated with a compare-and-swap so
  a concurrent push fails the merge.
- **Pull request reviews**: anyone signed in except the author can approve or request changes
  (one verdict per reviewer; submitting again replaces it). A standing "changes requested"
  review blocks merging until it is dismissed by someone with write access or the reviewer
  submits a new verdict. Reviews stay on the page as history when dismissed.
- **Branch protection** (repository settings → Protected branches): per-pattern rules (branch
  names or `*` globs like `release/*`) with a required approval count for merges, admin-only
  push/merge, and a deletion switch. Merges are refused until the approvals are in and by
  non-admins on admin-only branches; pushes to matching branches refuse deletions (unless
  allowed) and non-admin pushes, in both cases reported as a rejected ref in the Git status.
  Force-pushes are always refused on branches.
- **Administration** (admin accounts only; others get 403): `/admin` dashboard with user,
  suspended-user, repository, issue and pull-request counts and recent audit activity;
  `/admin/users` to suspend/unsuspend users and promote/demote admins (never your own account);
  `/admin/repositories` to list all repositories and delete one with its Git storage; and
  `/admin/audit` listing recorded actions. Audited actions: user suspend/unsuspend/promote/
  demote, repository delete (user and admin), rename, transfer, branch-protection and webhook
  changes. The Admin link appears in the header for admins.
- **External integration surface**: personal access tokens (Bearer) for commit statuses, the
  workflow dispatch API (`POST /api/repositories/{owner}/{repository}/actions/workflows/{workflow}/dispatches`
  with `{"ref": "branch"}`; the workflow is a name or file name and must list `manual`), the
  package/Cargo/npm/Composer registries, and signed outbound webhooks with `webhooks:retry`.
  Incoming HTTP to those endpoints is rate limited and each response documents its auth and
  failure statuses in [`docs/api.md`](docs/api.md).
- **CI workflows and bundled runner**: each repository reads JSON workflow definitions from
  `.gitferrum/workflows/<name>.json` on the default branch (`name`, `jobs`, `on` of `manual`,
  `push`, `schedule` with a five-field UTC cron `schedule`). A job is a name or an object
  `{"name": "build", "run": "cargo build"}`; runs start from the Actions page, on pushes to the
  default branch or on schedule. `/api/runner/jobs/claim` hands the oldest queued job to a
  runner registered for the repository (`command`, `sha`, `ref`, owner and repository are
  included), runners post log chunks and a success/failure report, and finished runs record a
  commit status plus optional artifacts. A runner's bearer token also grants read-only Git HTTP
  fetch of its one repository. `runner:work --token <runner token>` polls claims, checks out the
  commit, and runs each job command inside bubblewrap (`--unshare-pid/ipc/uts`, read-only
  filesystem with only the job directory writable, scrubbed environment; `--no-network` removes
  network; `--no-sandbox` skips isolation for local development). Add `run` commands to jobs for
  the bundled runner; jobs without one fail with a clear message and must be handled by an
  external runner.
- **Admin organizations and site settings**: `/admin/organizations` lists every organization with
  member and repository counts and lets an admin delete one that has no repositories (audited as
  `organization.deleted`); `/admin/settings` edits two site-wide switches stored in the `settings`
  table: **open registration** (off refuses new accounts with "Registration is closed.") and
  **maintenance mode** (every request except `/up`, `/metrics`, login/logout and `/admin` gets a
  plain 503 page, so an administrator can sign in and turn it off; the switch change is audited as
  `settings.updated`). The same page sets a per-repository storage quota in MiB (0 = unlimited):
  a push is refused with 413 "Repository storage quota exceeded." once the repository directory
  is at or above the limit; the limit is capped at 1048576 MiB. `/admin/tokens` lists every personal access token with its owner, prefix,
  last-used and expiry times and lets an admin revoke one (audited as `token.revoked`, never
  recording the token value). `/admin/jobs` monitors background workflow runs across every
  repository with job progress (`done/total`), event, ref and status, plus how many jobs are
  queued or running right now. `/admin/health` shows the storage root, repository count, process
  uptime and disk usage per storage area (repositories, LFS, packages, crates, npm, workflow
  artifacts) computed by walking those directories.
- **Observability**: `GET /metrics` returns process counters in Prometheus text format
  (`gitferrum_http_requests_total`, `gitferrum_http_responses_total{status=...}`,
  `gitferrum_http_request_duration_seconds_sum`, `gitferrum_git_upload_pack_total`,
  `gitferrum_git_receive_pack_total`, `gitferrum_lfs_uploads_total`,
  `gitferrum_lfs_upload_bytes_total`, `gitferrum_webhook_deliveries_total`,
  `gitferrum_webhook_failures_total`, `gitferrum_process_start_time_seconds`). Counters are
  in-memory and reset on restart; the endpoint is unauthenticated, so restrict it at the proxy
  if it shouldn't be public. A global middleware (`record_request_metrics`) counts every request
  and logs one structured line (`method`, `path`, `status`, `duration_ms`) through `tracing`;
  set `LOG_FORMAT=json` for JSON logs. `/up` stays the liveness check.
- **Maintenance commands** (console, see `laravel list`): `ssh:serve [--bind] [--host-key]`
  runs the SSH Git transport (see above); `webhooks:retry [--max-attempts 3] [--limit 100]`
  re-sends failed webhook deliveries; `integrity:check [--repository ID]`
  walks every reference and every reachable object (read-only) and exits 1 when anything fails
  to resolve or parse; `backup:create <target> [--repository ID]` copies bare Git directories and
  LFS objects into an empty directory with a JSON manifest holding each file's size and sha256;
  `backup:verify <target>` re-hashes everything and lists missing/changed files; `backup:restore
  <target>` verifies first, copies missing files back into storage, skips identical files and
  refuses to overwrite different ones. `backup:exercise <target>` proves a backup restores
  cleanly without touching live storage: it verifies the backup, restores it into a fresh
  temporary directory, runs the integrity check on every repository in the manifest, reports
  each one and removes the temporary directory. Backups cover storage only — the database is
  not included.
  `lfs:prune` removes unreferenced LFS objects (see Git LFS) and `repo:prune [--repository ID]
  [--dry-run]` deletes loose Git objects that no reference reaches (packs are left alone; with
  a dry run nothing is removed and the would-be deletions are listed). `repo:import <owner>
  <name> <path> [--visibility public|private]` migrates an existing bare Git repository from the
  local filesystem: it validates the path opens as a bare repository, creates the repository row
  (refusing an invalid name, unknown owner or duplicate name), copies every ref, object and pack
  into storage and records `pushed_at`. `repo:repack <owner> <repo>` packs every loose object
  (reachable or not) into one new pack file with a version 2 index, verifies a fresh handle can
  read each object, then removes the loose files; running it again reports that there is nothing
  loose to repack.
- **Git LFS**: the Git LFS batch API (`POST /{owner}/{repo}.git/info/lfs/objects/batch`),
  object upload (`PUT .../objects/{oid}`), download (`GET .../objects/{oid}`) and verify
  (`POST .../objects/{oid}/verify`). Oids must be 64 lowercase hex and every upload is checked
  against the sha256 of its bytes; objects live under `storage/lfs/{repository_id}/aa/{oid}`
  and are recorded in `lfs_objects`. Reads need read access (anonymous reads work on public
  repositories), uploads need write access on a non-archived repository; private repositories
  answer 404 to outsiders and 401 to anonymous callers. Deleting a repository removes its LFS
  directory. Per-repository storage quotas (`lfs_quotas`, set in the settings page's Git LFS
  section in MB; blank = unlimited) are enforced in the batch response and on upload with a 422
  and "LFS storage quota exceeded" message. `lfs:prune [--repository ID] [--dry-run]` deletes
  stored objects that no reachable LFS pointer blob references. Works with the real `git lfs`
  client (push, clone smudge verified).
- **Repository lifecycle**: rename (admins; storage is keyed by ids so nothing moves), fork into
  your account (copies the bare repository on disk and records the source; shown as "forked
  from" on the overview), transfer ownership (owner only; the bare directory moves to the new
  owner's namespace under the repository lock; collaborators stay), and comma-separated topics
  (lowercase letters, digits and `-`, up to 20, shown as chips on the overview). Deleting the
  source of a fork leaves the fork in place, detached.
- **Social**: star a repository (count on the overview page), watch it to get notified about
  its issues and pull requests, and follow other users (follower/following counts on profiles).
- **Releases**: release notes (Markdown) attached to an existing tag, with title, pre-release
  and draft flags; drafts are visible only to writers. Writers own/edit releases, admins delete
  them, the tag must exist and can only have one release; the Releases tab lists them with
  badges and links to the tag tree. Release asset attachments and downloads are not implemented
  yet.
- **Webhooks** (repository settings → Webhooks): admin-managed endpoints that receive a JSON
  POST for chosen events — `push`, issue opened/commented/closed, pull request opened/commented/
  closed/reviewed/merged, release published. Headers carry the event, a delivery id and, when
  a secret is set, `X-GitFerrum-Signature-256` (HMAC-SHA256 of the body). Every attempt is
  recorded with status, body excerpt (or the connection error) and the attempt count, and the
  page lists the last five deliveries per hook. `webhooks:retry [--max-attempts 3] [--limit 100]`
  re-sends failed deliveries (no response or a status outside 200–299) of active webhooks, oldest
  first, stopping at the attempt cap; successful deliveries and inactive hooks are skipped.
  Manual redelivery and branch/tag-specific events are not implemented yet; deliveries run
  inline with a 5 second timeout.
- **Rate limits** (framework `Throttle` middleware, counters in the cache store): login and
  registration share a `auth` bucket of 10 requests per minute per client (per user id when
  signed in, otherwise per IP), the JSON API under `/api` allows 60 requests per minute
  (`api` bucket), and the Git Smart HTTP + LFS endpoints share 120 requests per minute
  (`git-http` bucket). Exceeding a limit answers `429` with the rate-limit headers.
- **Password reset**: `/forgot-password` (linked from the login page) accepts an email and, when
  the address belongs to an account, emails a link to `/reset-password/{token}` via the `PasswordReset`
  mailable (`resources/views/mail/password-reset.html`) using the framework mailer. Only the
  sha256 of the 32-byte random token is stored (`password_reset_tokens`) with a 60 minute
  expiry; requesting a new link deletes older tokens for that user. Submitting the form with the
  token, matching email and a confirmed new password replaces the password hash, deletes every
  reset token of the user and redirects to `/login`; unknown, mismatched, consumed or expired
  tokens answer the same "invalid or has expired" validation error. Both POST routes are throttled
  (5 and 10 requests per minute in a `password-reset` bucket).
- **Email verification**: the settings page shows whether the account email is verified and, while
  it is not, offers a "Send verification email" button (`POST /email/verification-notification`,
  throttled 5/min, signed-in only). The link `/email/verify/{token}` (24 hour expiry, only the
  sha256 of the 32-byte token stored in `email_verification_tokens`, earlier tokens replaced on
  resend) set `email_verified_at` and deletes every verification token of the user; invalid,
  consumed or expired links redirect to `/login` with a message. Login is not blocked while the
  address is unverified.
- **Two-factor authentication (TOTP)**: Settings → Two-factor authentication (`/settings/two-factor`)
  starts a setup that stores a fresh base32 secret, shows it with its `otpauth://` URI, and enables
  the account once a 6-digit code is confirmed (`POST /settings/two-factor/confirm`). While enabled,
  the password step of `/login` signs nobody in: the pending user id waits in the session and the
  visitor must submit a current code on `/two-factor-challenge` (`Auth/TwoFactorChallenge`); codes
  are RFC 6238 HMAC-SHA1 6-digit values in 30 second steps with one step of clock skew either side.
  Confirming the setup generates eight single-use recovery codes (16 hex characters, stored as
  sha256 in `two_factor_recovery_codes`) and flashes them to the settings page once; on the
  challenge a value that is not a 6-digit code is checked against the unused recovery codes and
  spends the matched one. Disabling needs the account password (`DELETE /settings/two-factor`,
  `current_password` rule) and deletes the recovery codes.
- **Avatars**: the settings profile form takes an optional `avatar_url` (only `http://` or
  `https://` URLs up to 500 characters; an empty value clears it). The public user profile
  (`/users/{username}`) exposes it as `profile.avatar_url` and renders the image, falling back to
  the first letter of the name; organization profiles expose their `avatar_url` the same way.
- **OAuth sign-in (GitHub, Google)**: when `GITHUB_CLIENT_ID`/`GITHUB_CLIENT_SECRET` or
  `GOOGLE_CLIENT_ID`/`GOOGLE_CLIENT_SECRET` are set, the login page lists "Continue with …"
  links to `/auth/{provider}/redirect` and the provider returns to `/auth/{provider}/callback`.
  The framework `laravel::auth::social` module handles state, token exchange and profile fetch;
  the callback finds a linked account by provider id first, otherwise links by the provider's
  verified email (clearing the password of an unverified existing account), or creates a new
  account with a derived unique username and verified email. Unverified profiles and cancelled
  logins go back to `/login`; suspended accounts are refused; accounts with confirmed two-factor
  authentication must still pass `/two-factor-challenge`.
- **Organizations** (first slice): signed-in users create an organization from `/organizations/new`
  (the slug is derived from the name and must not clash with another organization or a
  username); `/organizations` lists every organization and `/organizations/{slug}` shows the
  profile (name, description, avatar URL, members) publicly. Owners edit the organization
  (`/organizations/{slug}/edit`: name, description, avatar URL; the slug stays fixed) and delete
  it, add existing users by username as member or owner, change member roles and remove members;
  any member may leave on their own. The last owner cannot be demoted or removed, and an
  organization needs at least one owner while it exists. Audit entries: `organization.created`,
  `organization.updated`, `organization.deleted`, `organization.member_added`,
  `organization.member_role_changed`, `organization.member_removed`. Organization repositories,
  invitations, teams and activity are described in the following organization slices.
- **Organization repositories** (second organizations slice): organization owners create
  repositories from `/organizations/{slug}` (`POST /organizations/{slug}/repositories` with
  `name`, `description`, `visibility`), and they live at `/{org-slug}/{repo}` next to user
  repositories: the router resolves the first path segment as a username when one exists, then
  as an organization slug. The organization page lists the repositories the viewer may read and
  opens with a dashboard row of counts (`stats` prop): members, visible repositories, teams and
  open issues / open pull requests across the visible repositories.
  Organization owners administer organization repositories (an `Admin` role on every one of
  them); plain organization members get no implicit access to private repositories and are
  granted access through collaborators like anyone else. Renaming checks names within the
  organization; personal repositories keep their own namespace, so the same name can exist in
  both. The bare Git directory stays in the storage namespace of the member who created the
  repository and is keyed by ids, so ownership is purely the `organization_id` column.
  Deleting an organization with repositories is refused. Repository settings offer a transfer to
  an organization the signed-in user owns (`POST /{owner}/{repo}/transfer` with `organization`,
  the same endpoint that transfers to another username): ownership becomes the organization,
  storage stays where it is, a name already used inside the organization is refused, and
  organization repositories cannot be moved back to a user through this endpoint.
- **Organization invitations**: organization owners send invitations from the organization page
  (`POST /organizations/{slug}/invitations` with `username` and optional `role` of `member` or
  `owner`) to an existing user who is not already a member; duplicates and existing members are
  rejected. Invitees see pending invitations on `/organizations` with Accept
  (`POST /invitations/{id}/accept`) and Decline (`DELETE /invitations/{id}`) buttons — accepting
  joins the organization with the invited role, declining leaves nothing behind. Only the invitee
  can accept or decline (404 for anyone else); owners revoke pending invitations
  (`DELETE /organizations/{slug}/invitations/{id}`). Owners see pending invitations on the
  organization page. Audit entries: `organization.invitation_sent`, `organization.invitation_accepted`,
  `organization.invitation_declined`, `organization.invitation_revoked`. E-mail delivery of
  invitations is not implemented.
- **Organization activity**: the organization page ends with an "Activity" feed (same shape as
  the dashboard feed) covering the organization's repositories, filtered to the repositories the
  viewer can read (public ones plus private ones their role grants). Organization-owned
  repositories in every activity feed now link through the organization slug
  (`/{org}/{repo}`) instead of the storage creator's username.
- **Teams** (third organizations slice): organization owners create teams from
  `/organizations/{slug}/teams` (name, description; the slug is derived from the name and unique
  per organization) and the creator joins as a maintainer. `/organizations/{slug}/teams/{team}`
  lists the team's members and repository grants: organization owners and team maintainers add
  organization members to the team, change roles (`maintainer` can manage, `member` only
  belongs) and remove members; any member may leave. Organization owners grant the team
  `read`, `write` or `admin` on one of the organization's repositories (re-granting updates the
  roll) and revoke grants. Team grants feed the same centralized role resolution as
  collaborators and organization ownership, so web pages, the API and Git transport all honor
  them; the highest grant wins, and losing team membership or a grant removes the access.
  Removing a user from the organization drops their team memberships there. Only organization
  owners delete teams; deletion cascades memberships and grants. Audit entries: `team.created`,
  `team.updated`, `team.deleted`, `team.member_added`, `team.member_role_changed`,
  `team.member_removed`, `team.repository_granted`, `team.repository_revoked`.
- **Inline review comments**: on the pull request page each changed line of the diff can carry
  review comments (`POST /{owner}/{repo}/pulls/{number}/inline-comments` with `path`, `line`
  (new-side line number) and `body`; `DELETE …/inline-comments/{comment}` removes one). The
  path must be a changed file of the diff and the line must exist on the new side of a hunk;
  only open pull requests accept new ones; any signed-in reader may comment, and the comment
  author or anyone with write access may delete. Comments render Markdown with mentions and
  cross-references, are shown under their line in the diff (with a per-line "Comment on this
  line" box for signed-in users) and the pull request author receives a `pull_request_commented`
  notification plus mention notifications. Each inline comment is a review thread with a resolve
  state: `POST …/inline-comments/{comment}/resolve` marks it resolved (stored with the resolving
  user) and `DELETE …/resolve` reopens it; only writers or the pull request author may toggle it
  (403 otherwise), resolved threads show a "Resolved" badge in the diff and the comment actions
  render "Resolve"/"Reopen" only for those users.
- **Generic package registry** (first registry slice; the plan allows registries incrementally):
  repositories can store named packages with versions at
  `/api/repositories/{owner}/{repo}/packages` (list), `PUT …/packages/{package}/{version}?filename=`
  (upload or replace; raw body ≤ 50 MiB; Bearer token with write access), `GET
  …/packages/{package}/{version}` (download with the stored filename; repository read access)
  and `DELETE` (write access). Names are lowercase letters, digits, `.`, `_`, `-`; versions add
  `+`; filenames allow letters, digits, `.`, `_`, `-`. The machine-readable payload lives in the
  packages storage directory keyed by sha256, and a `Packages` tab on the repository page lists
  packages and versions with download links.
- **Cargo crate registry (sparse)**: each repository exposes a sparse registry under
  `/api/crates/{owner}/{repo}/`: `index/config.json` advertises the download base and whether
  auth is required (private repositories answer index files and downloads only with a token),
  `index/{path}` serves one JSON line per published version at the path cargo derives from the
  crate name, `PUT api/v1/crates/new` accepts `cargo publish` bodies with a write token (sent as
  `Authorization: <token>` or `Bearer <token>`), stores the `.crate` by checksum and refuses
  duplicate versions with cargo's `{ errors: [{ detail }] }` shape, and
  `crates/{crate}/{version}/download` returns the bytes. Point cargo at it with
  `registries.gitferrum.index = "sparse+https://host/api/crates/{owner}/{repo}/index/"` and a
  credential token.
- **Container registry (Docker Registry HTTP API v2)**: repositories can be pushed to and pulled
  from at `/v2/{owner}/{repo}/` with `docker login host -u username -p <token>`: `/v2/` version
  check, blob uploads (POST session, PATCH bytes, PUT `?digest=sha256:…` verifies and stores),
  blob GET by digest, manifest PUT by tag or digest (JSON validated, digest must match when the
  reference is a digest, tags moved on success), manifest GET by tag or digest and
  `tags/list`. Authentication is HTTP Basic with a personal access token (Bearer also accepted);
  public repositories allow anonymous reads, private ones need a read token and pushes need
  write access on a non-archived repository. Blobs and manifests live in
  `<storage>/packages/registry` keyed by digest; uploads use a per-session temporary file.
- **Composer repository**: each repository exposes a Composer v2 repository under
  `/api/composer/{owner}/{repo}/`: `packages.json` returns `metadata-url` and
  `available-packages`, `p2/{vendor}/{package}` returns every version with its metadata and
  `dist` URL/shasum, `PUT {vendor}/{package}` publishes a version with a write token (JSON body
  with `version`, base64 zip in `dist`, optional verified `shasum` and Composer metadata fields),
  and `dists/{vendor}/{package}/{version}` serves the zip. Private repositories need a read
  token; see `docs/api.md`.
- **npm registry**: each repository exposes an npm registry under `/api/npm/{owner}/{repo}/`:
  `GET /{package}` returns the packument (every version's metadata plus `dist.tarball` on this
  host, `shasum` and `integrity`), `GET /{package}/-/{file}.tgz` returns the tarball and
  `PUT /{package}` accepts `npm publish` documents (write token; the base64 `.tgz` attachment is
  decoded, the declared shasum checked, duplicate versions refused, and the tarball stored by
  checksum). Unscoped package names only; private repositories answer the packument and tarballs
  only with a read token. Point npm at it with `npm publish --registry http://host/api/npm/{owner}/{repo}/`.
- **Release announcements**: publishing a release (creating a non-draft release or turning a
  draft into a published release) notifies the repository's watchers and owners with the
  `release_published` notification kind, subject set to the release name and linking to the
  release page; the actor never notifies themselves and drafts stay silent. The notifications
  page renders the new kind as "published release".
- **Commit statuses**: a token with write access reports statuses for a commit through the JSON
  API (`POST /api/repositories/{owner}/{repo}/statuses/{sha}` with `state` of `pending`,
  `success`, `failure` or `error`, a `context` name and optional `description` and
  `target_url`; the sha must be a full commit id in the repository). One row per
  (repository, sha, context): a new report replaces the previous one. `GET
  /api/repositories/{owner}/{repo}/commits/{sha}/statuses` returns the individual statuses and
  a combined state (failure on any failure/error, pending when anything is pending or nothing
  is reported, success otherwise) to anyone who can read the repository.
- **Required status checks**: branch protection rules accept a comma separated list of required
  status check contexts (`required_checks`); the branch protection settings page edits them. A
  pull request shows the combined state of its head commit plus which required checks are not
  passing yet, and merging is refused until every required context reports `success` for the
  head commit of the source branch. At most 20 contexts of up to 100 characters.
- **Reactions**: signed-in readers of a repository can react with the usual eight emoji
  (`+1`, `-1`, `laugh`, `hooray`, `confused`, `heart`, `rocket`, `eyes`) to an issue, an issue
  comment, a pull request or a pull request comment (`POST /{owner}/{repo}/reactions` toggles
  one reaction of the signed-in user; the reaction set constants live in `src/reactions.rs`).
  Counts and "you reacted" flags are shown under the body and each comment on the issue and
  pull request pages; unknown reactions/targets are validation errors and a target from another
  repository is a 404. Archived repositories reject reactions.
- **Activity feeds**: the dashboard ends with "Recent activity" across every repository the
  signed-in user can see, and each profile page (`/users/{username}`) has an "Activity" list
  of that user's actions. Events come from existing tables: repository created, issue opened,
  pull request opened, pull request merged, release published (drafts excluded) and discussion
  started, newest first, capped at 20 per page. Private repositories appear only for viewers
  who can see them (owners, collaborators, or the owner on their own profile). Comment, review
  and reply events, reactions and organization dashboards are not part of the feed yet.
- **Discussions**: each repository has a Discussions tab (`/{owner}/{repo}/discussions`).
  Threads live in `discussions` (numbered from #1 per repository, unique per repository) with
  replies in `discussion_replies`; any signed-in reader of a repository can start a thread and
  reply, guests can read public repositories, and writing is refused on archived repositories.
  Thread authors or write-access users may edit/delete a thread; reply authors or writers may
  delete a reply (others 403, missing rows 404). Bodies render through the Markdown path with
  mention and reference links; `@mentions` in threads and replies send `mention` notifications,
  and deleting a thread is audited (`discussion.deleted`).
- **Wiki**: every repository has a Wiki tab (`/{owner}/{repo}/wiki`). Pages live in `wiki_pages`
  (unique per repository slug) and are addressed by a slug derived from the title (lowercased
  letters, digits, single hyphens; `Hello, World!` → `hello-world`, duplicates are a validation
  error on the title). Any reader can list and view pages; writing, editing and deleting need
  write access and a repository that isn't archived. Bodies render through the same Markdown
  path as issues, including `@mention` and `#123` reference links; deleting a page is audited
  (`wiki.page_deleted`). Editing a title renames the slug and the old URL 404s.
- **Reviewer requests**: on an open pull request the author or anyone with write access can ask
  a user to review it (`POST /{owner}/{repo}/pulls/{number}/reviewers`, audited, removes via
  `DELETE …/reviewers/{username}`). Requested reviewers are listed in the pull request sidebar,
  the author of the pull request and unknown/already-requested users are rejected with
  validation errors, the reviewer gets a `review_requested` notification, and submitting a
  review clears that reviewer's request automatically.
- **Timelines**: issue and pull request pages end with a timeline of what happened, oldest
  first — opened, commits, comments, reviews, review dismissals, merged and (for issues) closed.
  Commit entries come from the existing commit list while a pull request is open, and after a
  two-parent merge from the merge commit's second parent; squash, rebase and fast-forward
  merges don't keep a separate commit list, so those timelines show no commit entries. Comment
  and review bodies in the timeline reuse the mention/reference links.
- **Mentions and references**: `@username` and `#123` in issue and pull request bodies, comments
  and review bodies become links when they resolve (`@name` → `/users/name`, `#123` → the issue
  page, or the pull request page when no issue has that number). Code spans and code blocks are
  left alone, as are email addresses and unknown names/numbers. Mentioning a user (on issue or
  pull request creation and on comments) records a `mention` notification for each mentioned
  account except the actor; self-mentions and duplicates don't notify. Rendering goes through
  the same sanitized Markdown path as before.
- **Notifications**: issues, comments, closes, pull requests, reviews, merges and closes notify
  the repository owner, the author, everyone who commented and the repository's watchers,
  minus the person who did it.
  `/notifications` lists them newest first with unread markers, "Mark read" per row and
  "Mark all as read"; the header shows the unread count. Inline review comments with resolve,
  required status checks and reviewer assignment are documented in their own bullets.
- **API**: `/api/version`, `/api/user`, `/api/users/{username}[/repositories]`,
  `/api/repositories/{owner}/{repo}` + `/branches`, `/tags`, `/commits`, commit statuses,
  packages, crates, npm, Composer registries, `/api/openapi.json` (see
  [`docs/api.md`](docs/api.md)).

Verified against a running server with the standard `git` client over HTTP and SSH (push,
clone, fetch, push update, branch push, annotated tag push, deploy-key fetch) and in the
browser (login, dashboard, repository, tree/file view, commit list and diff).

## Not implemented yet

Later phases of [`PLAN.md`](PLAN.md) remain future work:

- A third-party app marketplace/OAuth apps (external systems integrate with personal access
  tokens, commit statuses, workflow dispatch, the package registries and signed webhooks).
- Push over SSH is supported; `git-lfs-authenticate` over SSH is not.
- Release asset attachments and downloads, e-mail delivery of organization invitations.
- Syntax highlighting in the file viewer, shallow clones.
- Production hardening still missing: an independent security audit (the profiling workflow is
  documented in [`docs/profiling.md`](docs/profiling.md) and the `/metrics` latency histogram).

## Quick start

Requirements: Rust 1.100.1, Node 22+, PostgreSQL, the `laravel` CLI (optional).

```bash
cp .env.example .env        # set DATABASE_URL and APP_KEY
laravel migrate
npm install && npm run build
cargo run -- serve --port 8000
```

Then open `http://127.0.0.1:8000`, register, create a repository, create a token under
Settings → Access tokens, and:

```bash
git init -b main . && git add . && git commit -m "Initial commit"
git remote add origin http://127.0.0.1:8000/<user>/<repo>.git
git -c credential.helper='!f() { echo username=<user>; echo password=<token>; }; f' push -u origin main
```

Git 2.26+ negotiates protocol v2 automatically; clients forced to `protocol.version=0` or `1`
are served the v0/v1 advertisement and want/have fetch without side-band-less pack support being
needed (use `git -c protocol.version=2` to prefer v2).

Tests: `cargo test` (transport, HTTP, browser, auth, repository, token/API suites). See
[`docs/development.md`](docs/development.md) for setup, checks, and the manual acceptance
workflow.

## Documentation

- [`docs/architecture.md`](docs/architecture.md) — modules, request flow, authorization
- [`docs/git-engine.md`](docs/git-engine.md) — storage layout, verified gix APIs, protocol
  details, limits, test coverage
- [`docs/api.md`](docs/api.md) — HTTP API
- [`docs/security.md`](docs/security.md) — authentication, authorization, CSRF, Git hardening
- [`docs/development.md`](docs/development.md) — configuration, database, acceptance check
- [`docs/deployment.md`](docs/deployment.md) — building, environment, running, backups, monitoring
- [`docs/upgrading.md`](docs/upgrading.md) — in-place upgrades, migration behaviour, rollback
- [`docs/profiling.md`](docs/profiling.md) — latency histogram, perf/flame graphs, database and Git profiling
- [`PLAN.md`](PLAN.md) — the development plan and roadmap

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).

## Installation

### Option 1: One-Line Cross-Platform Install (Prebuilt Binaries)

The installer scripts auto-detect your OS, CPU architecture, macOS Rosetta 2, and Linux `glibc` vs static `musl`, verify SHA-256 checksums against `SHA256SUMS.txt`, install the bundle, and update `PATH`.

**Linux / macOS / Raspberry Pi (64-bit) / WSL:**
```sh
curl -fsSL https://raw.githubusercontent.com/MythEclipse/GitFerrum/main/scripts/install.sh | sh
```

With options (pin version, custom dir, macOS universal, or systemd/launchd service):
```sh
curl -fsSL https://raw.githubusercontent.com/MythEclipse/GitFerrum/main/scripts/install.sh \
  | sh -s -- --version v1.0.0 --dir /usr/local/bin --service
```

**Windows (PowerShell 5.1 & 7+ — x64 & ARM64):**
```powershell
irm https://raw.githubusercontent.com/MythEclipse/GitFerrum/main/scripts/install.ps1 | iex
```

With options (pin version, custom dir, or logon Scheduled Task):
```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/MythEclipse/GitFerrum/main/scripts/install.ps1))) -Version v1.0.0 -RegisterTask
```

**Uninstall** (preserves data directory unless `--purge-data` / `-PurgeData` is passed):
```sh
# Linux / macOS
curl -fsSL https://raw.githubusercontent.com/MythEclipse/GitFerrum/main/scripts/uninstall.sh | sh
```
```powershell
# Windows
irm https://raw.githubusercontent.com/MythEclipse/GitFerrum/main/scripts/uninstall.ps1 | iex
```

### Supported Cross-Platform Release Targets

Every `v*` tag push publishes signed, SHA-256-verified archives for **9 targets** plus a **multi-arch GHCR Docker image**:

| Platform / Device | Target Triple | Format |
|---|---|---|
| Linux x86_64 (glibc >= 2.35) | `x86_64-unknown-linux-gnu` | `.tar.gz` |
| Linux x86_64 (static musl — Alpine / legacy glibc) | `x86_64-unknown-linux-musl` | `.tar.gz` |
| Linux ARM64 (RPi 4/5 64-bit, Graviton, Oracle ARM) | `aarch64-unknown-linux-gnu` | `.tar.gz` |
| Linux ARM64 (static musl — Alpine ARM64, NAS/routers) | `aarch64-unknown-linux-musl` | `.tar.gz` |
| macOS Apple Silicon (M1–M4) | `aarch64-apple-darwin` | `.tar.gz` |
| macOS Intel (x86_64) | `x86_64-apple-darwin` | `.tar.gz` |
| macOS Universal (Apple Silicon + Intel via `lipo`) | `universal-apple-darwin` | `.tar.gz` |
| Windows x86_64 (MSVC) | `x86_64-pc-windows-msvc` | `.zip` |
| Windows ARM64 (Snapdragon X / Surface ARM — MSVC) | `aarch64-pc-windows-msvc` | `.zip` |
| Docker OCI Container (`ghcr.io/mytheclipse/gitferrum`) | `linux/amd64`, `linux/arm64` | Multi-arch image |

All release archives are verified against `SHA256SUMS.txt` and signed with GitHub build provenance attestations.

### Option 2: Docker (Multi-Arch `linux/amd64` & `linux/arm64`)

```sh
docker run -d \
  --name gitferrum \
  -p 8000:8000 \
  ghcr.io/mytheclipse/gitferrum:latest
```
