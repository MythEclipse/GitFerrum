# Architecture

GitFerrum is one Laravel for Rust application. The web UI, the HTTP API, and the Git Smart
HTTP endpoints live in the same process and share the same models, policies, and storage.

## Stack

| Component | Version |
| --- | --- |
| Laravel for Rust (`laravel-rust`) | 0.3.0 |
| Rust toolchain | 1.100.1 (edition 2024) |
| Git library (`gix`) | 0.91.0, feature `sha1` |
| Pack writer (`gix-pack`) | 0.78.0 |
| Markdown (`pulldown-cmark`) | 0.13.6 |
| Database | PostgreSQL (framework `database-postgres` driver) |
| Frontend | Vite + React 19 + Inertia (`@inertiajs/react`), Tailwind CSS 4 |
| Router | axum 0.8 (through the framework) |

## Module map

```
src/
├── app.rs                    Application wiring (auth, routes, middleware)
├── routes/
│   ├── web.rs                Browser pages and forms (web middleware group)
│   ├── api.rs                Read-only JSON API under /api
│   └── git.rs                Git Smart HTTP, no session/CSRF middleware
├── http/
│   ├── handlers/
│   │   ├── auth.rs           Register, login, logout
│   │   ├── dashboard.rs      The signed-in user's repositories
│   │   ├── profiles.rs       Public user profile
│   │   ├── settings.rs       Profile settings page and update
│   │   ├── settings_password.rs
│   │   ├── personal_access_tokens.rs
│   │   ├── ssh_keys.rs
│   │   ├── repositories.rs   Create/show/edit/update/destroy
│   │   ├── repository_collaborators.rs
│   │   ├── browser.rs        Tree, blob, raw, commits, diff, blame, branches, tags
│   │   ├── access.rs         Repository access lookup shared by handlers
│   │   ├── issues.rs         Issue list/show/create/edit/state/delete
│   │   ├── issue_comments.rs
│   │   ├── labels.rs         Label CRUD
│   │   ├── milestones.rs     Milestone CRUD
│   │   ├── pull_requests.rs  Pull request list/show/create/edit/state/merge
│   │   ├── pull_request_comments.rs
│   │   ├── pull_request_reviews.rs  Approve / request changes / dismiss
│   │   ├── branch_protections.rs    Protected branches settings (admin only)
│   │   ├── notifications.rs  Notification inbox, mark read / mark all
│   │   ├── social.rs         Stars, watches, follows
│   │   ├── webhooks.rs       Webhook settings and recent deliveries (admin only)
│   │   ├── admin.rs          Admin area: counts, users, repositories, audit log
│   │   ├── mail.rs           Mailables (password reset and email verification)
│   │   ├── composer.rs       Composer v2 repository (metadata, dist download, publish)
│   │   ├── containers.rs     Docker Registry HTTP API v2 (blobs, uploads, manifests, tags)
│   │   ├── deploy_keys.rs    Repository deploy keys (store, destroy)
│   │   ├── mirror.rs         Pull mirror settings and sync
│   │   ├── timeline.rs       TimelineEntry + sort for issue and pull request timelines
│   │   ├── pull_request_reviewers.rs  Ask for / drop reviewers on a pull request
│   │   ├── wiki.rs           Wiki index/show/form handlers and slug derivation
│   │   ├── discussions.rs    Discussion threads, replies, numbering and moderation
│   │   ├── organizations.rs  Organization profiles, owners, members, roles, repositories and activity
│   │   ├── packages.rs       Packages page and the generic package registry API
│   │   ├── crates.rs         Cargo sparse registry (index, publish, download)
│   │   ├── npm.rs            npm registry (packument, publish, tarball download)
│   │   ├── password_reset.rs Password reset request, token email and reset
│   │   ├── email_verification.rs Email verification link sending and consumption
│   │   ├── workflows.rs      Actions page, run trigger/cancel, runner setup and runner agent API
│   │   ├── organization_invitations.rs  Invitations: send, revoke, accept, decline, listings
│   │   ├── teams.rs          Organization teams, team members and team repository grants
│   │   ├── reactions.rs      POST /{owner}/{repo}/reactions toggle handler
│   │   ├── pull_request_inline_comments.rs  Diff-anchored review comments (store, destroy)
│   │   ├── lfs.rs            Git LFS batch, upload, download, verify
│   │   ├── releases.rs       Release notes attached to tags (drafts, pre-releases)
│   │   ├── comments.rs       CommentView shared by issue and pull request pages
│   │   ├── git.rs            info/refs, upload-pack, receive-pack + Basic auth
│   │   └── api.rs            API endpoints
│   └── middleware/
│       └── handle_inertia_requests.rs   Shared props: name, status flash, auth user
├── models/                   User, Repository, RepositoryCollaborator,
│                             PersonalAccessToken, SshKey, Issue, IssueComment,
│                             Label, Milestone, PullRequest, PullRequestComment,
│                             PullRequestReview, BranchProtection, Notification,
│                             RepositoryStar, RepositoryWatch, Follow, Release,
│                             Webhook, WebhookDelivery, RepositoryFork, RepositoryTopic,
│                             AuditLog, LfsObject, LfsQuota
│                             (+ factories, policies)
├── git/
│   ├── storage.rs            Storage paths, repository lock
│   ├── engine.rs             init/open/remove, ref listing, revision resolution, HEAD
│   ├── browse.rs             Commits, trees, blobs, diffs (Myers), blame, history
│   ├── summary.rs            Repository overview payload
│   ├── merge.rs              Mergeability, merge commits, squash, commits-between
│   ├── lfs.rs                LFS object storage: sha256 oids, store/read/remove
│   ├── maintenance.rs        Read-only reachability walk: refs -> commits/trees/blobs/tags
│   ├── gc.rs                 Reachable-object set and loose-object prune (repo:prune)
│   ├── templates.rs          Issue templates read from .github/ISSUE_TEMPLATE on the default branch
│   ├── backup.rs             Storage backup: copy, sha256 manifest, verify, restore
│   ├── transport/
│   │   ├── pktline.rs        pkt-line framing
│   │   ├── pack.rs           Reachability, object selection, pack building
│   │   ├── upload_pack.rs    Protocol v2: advertisement, ls-refs, fetch
│   │   └── receive_pack.rs   Advertisement, pack indexing, ref updates, report
│   └── error.rs              GitError -> HTTP error conversion
├── notifications.rs          Notification fan-out helper (recipients + watchers, never the actor)
├── ssh.rs                    SSH Git transport (russh server: clone/fetch/push with account and deploy keys)
├── webhooks.rs               Outbound webhook dispatch: event list, HMAC signing, delivery rows
├── activity.rs               Activity feeds for the dashboard and profiles
├── audit.rs                  Audit log recorder (actor, action key, summary)
├── mail.rs                   Mailables (password reset and email verification)
├── metrics.rs                In-memory counters and Prometheus text rendering
├── packages.rs               Generic package storage under the storage path
├── reactions.rs              Reaction set, toggle and grouped chips
├── two_factor.rs             TOTP secrets, codes and otpauth URIs (RFC 6238)
├── quotas.rs                 Directory usage walk and storage quota conversion
├── settings.rs               Site-wide key/value settings (registration, maintenance mode, quota)
├── statuses.rs               Commit statuses, combined state and required-check evaluation
├── git/repack.rs             Loose object packing into a packfile with a v2 index
├── git/mirror.rs             Pull mirror sync: local bare path (object copy, ref update, HEAD
│                             fixup) or remote Git URL (git fetch, prune, default branch)
├── console/mirrors.rs        mirrors:add (create repo + mirror), mirrors:sync (scheduled sync)
├── console/maintenance.rs    integrity:check, backup:*, lfs:prune, repo:prune, repo:import,
│                             repo:repack, webhooks:retry, ssh:serve commands
├── lfs.rs                    LFS quota and usage lookups (fits check)
├── support/mentions.rs       @name / #123 token scanning (skips code, emails)
├── support/references.rs     Builds link targets for a page's mentions and references
├── support/markdown.rs       README rendering, raw HTML dropped, unsafe links neutralized
├── support/glob.rs           Branch pattern matching (`release/*`)
└── config/git.rs             GIT_STORAGE_PATH (default storage/repositories)
```

## Request flow

- **Web pages** live in the `web` middleware group (session, cookies, CSRF, Inertia). Handlers
  return `inertia::render("Page", props! { .. })`. Mutations redirect back with a `status`
  flash message that `HandleInertiaRequests` shares on the next page.
- **API** routes live under `/api` and authenticate with `Authorization: Bearer <token>` (a
  personal access token). Guests can read public resources.
- **Git routes** are registered without a middleware group: no session and no CSRF, because a
  Git client sends neither. Authentication is HTTP Basic in the handler, the password being a
  personal access token or the account password.

## Authorization

- `RepositoryPolicy` (in `src/models/repository.rs`) decides access through the user's role.
- Roles are ordered `Read < Write < Admin < Owner`; owners get `Owner` implicitly, collaborators
  get their stored role, and public repositories grant `Read` to everyone.
- Private resources answer `404` to users without access, so their existence isn't disclosed.
- Suspended accounts have no role at all and cannot authenticate.
- Routes that need a signed-in user use the framework's `Authenticate` middleware; tests fill
  the `Authenticated<User>` extractor. Handlers that also serve guests take `Auth<User>` and call
  `.user()`.
- Git push requires `Write` and an unarchived repository; any other authenticated user gets
  `403`, a guest gets `401` to trigger the credential prompt.

## Error handling

`GitError` carries the categories `NotFound`, `Protocol`, `Invalid`, `Locked`, and `Io`/`Gix`
failures. Handlers convert them into Laravel errors: protocol failures are `400`, a killed Git
task is `500`. Missing repositories in storage surface as errors instead of an empty page.

## Code-safety decisions

- Repository paths come from database ids only (`users/{owner_id}/{repository_id}.git`);
  repository names, usernames, and file paths never reach the filesystem layout.
- Tree paths from the browser are normalized (`..`, backslashes, NUL, leading `/` are rejected)
  before any traversal.
- `raw` serves text as `text/plain` and everything else as an attachment, so committed HTML or
  SVG can't execute script on the application origin.
- README HTML is produced server-side; raw HTML in the Markdown is dropped and links/images
  with schemes other than `http`, `https`, `mailto`, or relative paths are neutralized.
- Personal access tokens are stored as SHA-256 hashes (`gfr_` + 32 random bytes, shown once).
- Usernames are lowercase ASCII and reserved names (`settings`, `login`, ...) are refused so
  they can't shadow routes.
