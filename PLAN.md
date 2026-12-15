# GitFerrum — Development Plan and Specification

## 1. Project Overview

**GitFerrum** is a self-hosted Git forge built entirely with the **Laravel Rust framework**. Its goal is to provide functionality comparable to Gitea, allowing users and organizations to host Git repositories, collaborate on code, manage issues and pull requests, and operate their own development platform.

GitFerrum should be designed as a modular, maintainable, secure, and production-ready application.

### Core objectives

- Self-hosted Git repository hosting.
- Git clone, fetch, and push through standard Git clients.
- Repository and organization management.
- Code browsing, commit history, branches, tags, and diffs.
- Pull requests and code reviews.
- Issue tracking and project collaboration.
- SSH and HTTP Git transport.
- Webhooks, releases, and Git LFS.
- Administration, audit logs, and operational monitoring.
- Extensible architecture for future CI/CD and package registries.

### Delivery scope

This document describes the target product; it is not a request to implement every listed feature in one change. Deliver functionality through the roadmap's ordered, independently verifiable phases.

The initial usable release covers Phases 0–3: a validated starter application, authenticated repository creation, Git Smart HTTP push/clone/fetch, and repository browsing. Organizations, pull requests, LFS, CI/CD, package registries, and other later-phase features remain out of that release until their phase is explicitly started.

Treat every technology and capability assumption as unverified until Phase 0 records evidence for the installed framework and dependency versions. If a phase gate fails, document the blocker and revise the implementation approach before proceeding; do not silently substitute a framework or Git implementation.

### Technology requirements

| Component | Technology |
|---|---|
| Backend framework | Laravel Rust |
| Language | Rust |
| Git implementation | gitoxide (`gix`) where supported |
| Frontend | Existing Laravel Rust starter-kit frontend |
| Frontend integration | Inertia, following generated starter |
| Database | Framework-supported relational database |
| Repository storage | Local filesystem initially |
| Build system | Cargo |
| Frontend tooling | Existing starter-kit package manager and Vite setup |

Do not replace the framework or introduce a second web application.

---

## 2. Mandatory Architecture Constraints

These constraints are mandatory.

### 2.1 Laravel Rust is the application framework

Create the project using:

```bash
laravel new gitferrum --rust
```

GitFerrum must be implemented inside the generated Laravel Rust application.

Laravel Rust is a native Rust framework. Do not confuse it with PHP Laravel.

### 2.2 Preserve the official starter-kit structure

Before implementing features:

1. Inspect the generated project.
2. Read the root `AGENTS.md`, if present.
3. Read relevant framework documentation for the exact installed version.
4. Inspect existing routes, handlers, models, middleware, migrations, frontend pages, and tests.
5. Follow existing conventions rather than imposing a new architecture.

The existing structure should remain the foundation:

```text
gitferrum/
├── AGENTS.md
├── Cargo.toml
├── Cargo.lock
├── build.rs
├── package.json
├── vite.config.ts
├── public/
├── resources/
│   └── js/
│       ├── components/
│       ├── layouts/
│       ├── pages/
│       ├── hooks/
│       └── lib/
├── database/
│   └── migrations/
├── src/
│   ├── app.rs
│   ├── routes/
│   │   ├── web.rs
│   │   ├── api.rs
│   │   └── channels.rs
│   ├── http/
│   │   ├── handlers/
│   │   └── middleware/
│   ├── models/
│   ├── config/
│   ├── console/
│   ├── events/
│   └── listeners/
├── storage/
└── tests/
```

This is a reference to the starter-kit conventions, not a requirement to recreate every directory. Preserve the actual generated structure and adapt to its installed version.

### 2.3 Domain organization

Add GitFerrum-specific modules inside the existing application structure.

A possible organization:

```text
src/
├── app.rs
├── routes/
├── http/
│   ├── handlers/
│   │   ├── auth/
│   │   ├── users/
│   │   ├── repositories/
│   │   ├── git/
│   │   ├── organizations/
│   │   ├── issues/
│   │   ├── pull_requests/
│   │   ├── releases/
│   │   └── administration/
│   └── middleware/
├── models/
├── services/
│   ├── repositories/
│   ├── permissions/
│   ├── organizations/
│   ├── issues/
│   └── pull_requests/
├── git/
│   ├── engine.rs
│   ├── repository.rs
│   ├── storage.rs
│   ├── objects.rs
│   ├── references.rs
│   ├── packfile.rs
│   ├── transport/
│   ├── operations/
│   └── errors.rs
├── config/
├── console/
├── events/
└── listeners/
```

Treat this as a logical proposal. Follow the starter kit's conventions and avoid unnecessary directories, abstractions, or empty modules.

### 2.4 Prohibited architecture changes

Do not:

- Introduce PHP Laravel.
- Create a separate Axum application for GitFerrum.
- Create independent `apps/web` and `apps/git-service` applications.
- Split the application into microservices without an explicit requirement.
- Introduce a Cargo workspace without a concrete technical reason.
- Replace the generated Inertia frontend with another frontend architecture.
- Reimplement framework features that already exist.
- Create speculative abstractions before they are needed.
- Silently use the system Git executable as a fallback for missing gitoxide functionality.

The Git engine must be integrated as part of the same Laravel Rust application.

---

## 3. Git Engine

The Git engine is the most critical technical component.

Use `gitoxide` (`gix`) as the primary Git implementation where its APIs and maturity support the required operations.

Do not assume that gitoxide automatically provides every server-side Git protocol feature. Verify each capability against the installed crate version and its official documentation.

### 3.1 Git engine responsibilities

Implement a Git engine responsible for:

- Repository initialization.
- Opening existing repositories.
- Object database access.
- Commit and tree inspection.
- Blob access.
- Reference management.
- Branch and tag operations.
- Packfile handling.
- Repository validation.
- Fetch and push operations.
- Repository locking and concurrency.
- Garbage collection and integrity checks.

### 3.2 Repository storage

Use bare Git repositories for hosted repositories.

Suggested storage layout:

```text
storage/
└── repositories/
    ├── users/
    │   └── username/
    │       └── repository.git/
    └── organizations/
        └── organization-name/
            └── repository.git/
```

Repository paths must be derived from trusted database identifiers or validated internal mappings.

Never directly concatenate untrusted user input into filesystem paths.

### 3.3 Repository lifecycle

Support:

- Create repository.
- Initialize bare repository.
- Clone repository.
- Fetch repository.
- Push changes.
- Rename repository.
- Transfer ownership.
- Archive repository.
- Delete repository.
- Restore repository where supported.
- Fork repository.
- Mirror repository.
- Repository backup and restore.

Repository metadata belongs in the database. Git objects, references, and commit history remain authoritative in Git storage.

Avoid duplicating authoritative Git state in database tables.

### 3.4 Git protocol implementation

Implement Git Smart HTTP.

Required endpoints:

```text
GET  /{owner}/{repository}.git/info/refs
POST /{owner}/{repository}.git/git-upload-pack
POST /{owner}/{repository}.git/git-receive-pack
```

Support:

- Service discovery.
- Upload-pack.
- Receive-pack.
- Protocol negotiation.
- Reference advertisement.
- Packfile streaming.
- Fetch negotiation.
- Push processing.
- Authentication.
- Authorization.
- Ref update validation.
- Proper Git protocol error responses.

The implementation must work with standard Git clients.

Validate with:

```bash
git clone https://example.com/owner/repository.git

git fetch origin

git push origin main
```

Do not implement an endpoint that merely returns success without actually processing Git protocol requests.

### 3.5 SSH transport

Support SSH Git access.

Required capabilities:

- SSH key registration.
- Public key validation.
- Key fingerprint generation.
- Key revocation.
- User and repository authorization.
- Git command dispatch.
- Push and fetch support.
- Audit logging.

SSH authentication must be tied to the application's identity and permission system.

Do not execute arbitrary shell commands from SSH requests.

### 3.6 Git correctness

Test:

- Empty repository initialization.
- Initial commits.
- Multiple branches.
- Annotated and lightweight tags.
- Fetch and push.
- Force push restrictions.
- Non-fast-forward updates.
- Concurrent pushes.
- Repository corruption handling.
- Large packfiles.
- Interrupted network requests.
- Object integrity.

If a required capability is unavailable in the selected gitoxide version, document the limitation and investigate an appropriate Rust-native implementation before proceeding.

Do not invent APIs or silently introduce an external Git CLI dependency.

---

## 4. Authentication and Identity

Implement a complete identity system.

### Features

- User registration.
- Login and logout.
- Email verification.
- Password reset.
- Session management.
- Two-factor authentication.
- Personal access tokens.
- OAuth integration.
- SSH public keys.
- User profiles.
- Avatar management.
- Account settings.
- Account suspension.
- Account deletion.

### Security requirements

- Secure password hashing.
- Session expiration and invalidation.
- Token hashing at rest.
- Rate limiting.
- Login abuse protection.
- CSRF protection where applicable.
- Secure cookie configuration.
- Audit logs for sensitive operations.

Use the authentication mechanisms provided by Laravel Rust wherever they meet the requirements.

Do not invent framework APIs. Verify the exact installed version.

---

## 5. Repository Management

Each repository should have:

- Owner.
- Name.
- Description.
- Visibility.
- Default branch.
- Creation timestamp.
- Updated timestamp.
- Repository size.
- Archived status.
- Fork relationship.
- Clone URLs.

### Repository visibility

Support:

- Public.
- Private.
- Internal, where applicable to organization membership.

### Repository features

- Create and delete repositories.
- Rename repositories.
- Transfer repository ownership.
- Fork repositories.
- Archive repositories.
- Repository initialization.
- README templates.
- `.gitignore` templates.
- License templates.
- Default branch management.
- Collaborator management.
- Deploy keys.
- Branch protection.
- Repository settings.
- Repository activity.
- Repository topics.
- Stars and watches.

### Repository permissions

Implement role-based access:

| Role | Capabilities |
|---|---|
| Read | View and clone |
| Write | Push changes |
| Admin | Manage repository settings and access |
| Owner | Full ownership and transfer controls |

Every operation must check authorization on the server side.

Frontend visibility is not an authorization mechanism.

---

## 6. Code Browser

Provide a complete web-based repository browser.

### Repository overview

Display:

- Repository description.
- README.
- Default branch.
- Latest commit.
- Branch count.
- Tag count.
- Clone URLs.
- Repository activity.

### File browser

Support:

- Directory tree.
- File listing.
- File contents.
- Raw file access.
- Syntax highlighting.
- File download.
- File history.
- Commit information.
- Branch selection.
- Tag selection.

### Commit history

Display:

- Commit hash.
- Author.
- Committer.
- Commit message.
- Commit timestamp.
- Changed files.
- Parent commits.

### Additional code navigation

- Branch comparison.
- Commit comparison.
- Unified diff.
- File blame.
- File history.
- Code search.
- Repository search.

Large files must be streamed or paginated where appropriate.

Do not load entire repositories into memory just to render a single file.

---

## 7. Pull Requests and Code Reviews

Implement a complete pull request workflow.

### Pull request creation

A pull request should contain:

- Source repository.
- Target repository.
- Source branch.
- Target branch.
- Title.
- Description.
- Author.
- Status.
- Creation timestamp.

### Pull request functionality

- Create pull request.
- Close pull request.
- Reopen pull request.
- Update title and description.
- View changed files.
- Unified and split diffs.
- Inline code comments.
- General discussion comments.
- Reviewer assignment.
- Review approval.
- Request changes.
- Review dismissal.
- Merge conflict detection.
- Mergeability status.
- Pull request timeline.

### Merge strategies

Support:

- Merge commit.
- Squash merge.
- Rebase merge, where technically supported.

### Branch protection

Allow repository administrators to configure:

- Required approvals.
- Required reviewers.
- Required status checks.
- Restricted push access.
- Force-push restrictions.
- Protected branch deletion restrictions.

Merge operations must validate the latest repository state and permissions immediately before updating references.

---

## 8. Issue Tracking

Implement:

- Create issues.
- Edit issues.
- Close and reopen issues.
- Comments.
- Labels.
- Milestones.
- Assignees.
- Reactions.
- Mentions.
- Issue templates.
- Issue references.
- Issue activity timeline.
- Issue filtering and searching.

Issue permissions must follow repository and organization access policies.

---

## 9. Organizations and Teams

Support organization accounts.

### Organization features

- Create organization.
- Edit organization profile.
- Organization avatar.
- Organization members.
- Organization invitations.
- Organization repositories.
- Organization settings.
- Organization activity.

### Teams

Support:

- Team creation.
- Team deletion.
- Team membership.
- Team repository access.
- Team permissions.
- Team administration.

Access control must be centralized and reusable across repositories, issues, pull requests, and Git transport.

---

## 10. Collaboration Features

Implement:

- Repository stars.
- Repository watches.
- User following, if supported by the product design.
- Discussions.
- Wiki.
- Notifications.
- Mentions.
- Activity feeds.
- Release announcements.
- User and organization dashboards.

Notifications should support:

- Mark as read.
- Mark all as read.
- Notification preferences.
- Relevant event links.

Use framework-supported events and background processing where appropriate.

---

## 11. Git LFS

Implement Git Large File Storage support.

Features:

- LFS object upload.
- LFS object download.
- Batch API.
- Object verification.
- Repository association.
- Storage quotas.
- Authorization.
- Cleanup of unreferenced objects.

Do not treat LFS objects as ordinary Git blobs.

Ensure uploaded object hashes and sizes are validated.

---

## 12. Webhooks and Integrations

Support repository and organization webhooks.

### Events

- Repository created.
- Repository deleted.
- Push.
- Branch created.
- Branch deleted.
- Tag created.
- Pull request opened.
- Pull request closed.
- Pull request merged.
- Issue opened.
- Issue closed.
- Release published.
- Comment created.

### Webhook requirements

- Configurable event subscriptions.
- Signed payloads.
- Delivery history.
- Retry handling.
- Timeout handling.
- Secret rotation.
- Delivery status.
- Manual redelivery.

Protect webhook delivery from SSRF.

Validate destinations and prevent access to internal or restricted network resources.

---

## 13. Releases and Packages

### Releases

Support:

- Create release.
- Edit release.
- Delete release.
- Release notes.
- Tag association.
- Prerelease status.
- Release attachments.
- Asset downloads.

### Package registries

Design the application to support package registries incrementally:

- Cargo.
- npm.
- Composer.
- Generic packages.
- Container images.

Do not implement every registry in the initial milestone.

Each registry must follow its actual protocol and authentication requirements.

---

## 14. CI/CD and Runners

CI/CD should be a later development phase.

Potential features:

- Workflow definitions.
- Workflow execution.
- Job scheduling.
- Runner registration.
- Runner authentication.
- Build logs.
- Artifacts.
- Job cancellation.
- Workflow status checks.

### Critical security requirements

Never execute untrusted repository code inside the privileged application process.

Runners must be isolated from the main application and database credentials.

Use an appropriate sandbox or isolated execution environment.

Apply CPU, memory, disk, time, and network restrictions.

Do not expose host credentials or unrestricted host filesystem access to jobs.

---

## 15. Administration

Implement an administrative interface for:

- User management.
- Organization management.
- Repository management.
- Site configuration.
- Registration settings.
- Authentication settings.
- Email settings.
- Storage settings.
- Token management.
- Audit logs.
- Background job monitoring.
- System health.
- Repository quotas.
- Storage quotas.
- Maintenance mode.

Administrative operations must be audited.

---

## 16. Database Design

Use the database and migration conventions provided by Laravel Rust.

Potential entities include:

### Identity

- users
- sessions
- personal_access_tokens
- ssh_keys
- oauth_accounts
- two_factor_methods

### Organizations

- organizations
- organization_members
- teams
- team_members
- team_repositories
- invitations

### Repositories

- repositories
- repository_collaborators
- repository_deploy_keys
- repository_settings
- repository_topics
- repository_stars
- repository_watches
- repository_forks

### Issues

- issues
- issue_comments
- issue_labels
- labels
- milestones
- issue_assignees
- issue_reactions

### Pull requests

- pull_requests
- pull_request_reviews
- pull_request_comments
- pull_request_reviewers
- pull_request_labels
- pull_request_commits

### Other features

- releases
- release_assets
- webhooks
- webhook_deliveries
- notifications
- audit_logs
- lfs_objects
- packages
- package_versions

This is a logical schema proposal. Inspect existing models and migrations before creating tables.

Use foreign keys, indexes, unique constraints, and appropriate transaction boundaries.

Do not store Git objects or duplicate the entire Git commit graph in relational tables.

---

## 17. Frontend and User Experience

Use the frontend generated by the Laravel Rust starter kit.

Preserve its:

- Inertia integration.
- Existing frontend framework.
- Component conventions.
- Routing patterns.
- TypeScript configuration.
- Styling system.
- Build configuration.
- Package manager.

Do not assume Vue, React, or another frontend choice without inspecting the generated project. If the generated starter uses React and TypeScript, continue with React and TypeScript.

### Main pages

- Landing page.
- Login.
- Registration.
- Dashboard.
- User profile.
- User repositories.
- Repository overview.
- Repository code browser.
- Commit history.
- Branches.
- Tags.
- Issues.
- Pull requests.
- Pull request details.
- Releases.
- Organizations.
- Organization settings.
- Repository settings.
- User settings.
- Administration.

### UI requirements

- Responsive layout.
- Consistent navigation.
- Accessible components.
- Loading states.
- Empty states.
- Error states.
- Confirmation for destructive actions.
- Pagination.
- Search and filtering.
- Clear permission feedback.

Do not build a separate frontend application.

---

## 18. Security Requirements

Security must be considered from the beginning.

### Git security

- Validate repository ownership.
- Validate every Git operation.
- Prevent unauthorized fetches and pushes.
- Validate reference updates.
- Prevent path traversal.
- Prevent repository path manipulation.
- Restrict force pushes where required.
- Apply upload size limits.
- Handle malformed packfiles safely.
- Prevent concurrent update corruption.

### Application security

- Authentication and authorization.
- CSRF protection.
- XSS prevention.
- SQL injection prevention.
- Secure session management.
- Rate limiting.
- Secure secret storage.
- Audit logging.
- Input validation.
- Safe archive extraction.
- Secure file upload handling.

### Infrastructure security

- Restrict filesystem permissions.
- Protect application secrets.
- Avoid running as root.
- Isolate background jobs.
- Isolate CI runners.
- Restrict outbound requests.
- Implement backup and recovery procedures.

Security checks must be enforced on the backend, not only through the frontend.

---

## 19. Performance and Scalability

Design for repositories with different sizes and activity levels.

Requirements:

- Stream Git packfiles.
- Avoid unnecessary full repository scans.
- Avoid loading large blobs into memory.
- Paginate large datasets.
- Add database indexes.
- Cache appropriate read-heavy metadata.
- Use background jobs for expensive operations.
- Use repository-level locking where necessary.
- Avoid blocking request handlers with long-running work.
- Implement storage quotas.
- Monitor memory and CPU usage.

Do not add distributed infrastructure prematurely.

Start with a maintainable single-instance deployment and design clear extension points.

---

## 20. Testing Strategy

Testing is mandatory.

### Unit tests

Test:

- Permission evaluation.
- Repository path resolution.
- Git object operations.
- Reference validation.
- Authentication policies.
- Issue state transitions.
- Pull request state transitions.

### Integration tests

Test:

- User registration.
- Repository creation.
- Repository access.
- HTTP Git discovery.
- Clone.
- Fetch.
- Push.
- Branch creation.
- Tag creation.
- Pull request creation.
- Merge operations.
- Organization permissions.
- Webhook delivery.

### Git interoperability tests

Use actual standard Git clients in test environments.

Example:

```bash
git init
git add .
git commit -m "Initial commit"

git remote add origin https://example.com/user/repository.git
git push -u origin main

git clone https://example.com/user/repository.git
```

Verify the resulting repository contents and references.

Do not rely only on mocked Git protocol responses.

### Regression tests

Every bug fix should include a regression test where practical.

---

## 21. Development Roadmap

Development must be incremental. Each phase must result in a working, tested application. Complete and record a phase's exit criteria before treating its dependent phase as ready. Keep evidence limited to commands and behavior actually verified; do not infer completion from routes, UI, or schema alone.

### Phase 0 — Framework and Architecture Validation

Tasks:

1. Generate the official Laravel Rust starter kit.
2. Inspect its complete structure.
3. Read the framework's version-specific documentation.
4. Understand its routing and handler conventions.
5. Understand its models and migrations.
6. Understand authentication and middleware.
7. Understand Inertia frontend integration.
8. Evaluate gitoxide capabilities.
9. Define repository storage conventions.
10. Define Git protocol implementation strategy.
11. Establish testing and CI.
12. Document architecture decisions.

Deliverables:

- Working Laravel Rust application.
- Architecture documentation.
- Dependency compatibility report.
- Initial database setup.
- Basic health endpoint.
- Working frontend.

Exit criteria:

- The generated starter application starts using its documented development command.
- Database setup and migrations succeed, the health endpoint responds successfully, and the generated frontend loads.
- The exact framework, Rust toolchain, and gitoxide versions are recorded.
- A capability note records the verified Git operations available in those versions and the chosen Rust-native approach for any missing server-side protocol functionality.
- No unresolved framework or protocol feasibility blocker is being hidden by a placeholder or unverified fallback.

### Phase 1 — Identity and Repository Management

Implement:

- Authentication.
- User profiles.
- SSH key management.
- Repository creation.
- Repository metadata.
- Public and private visibility.
- Repository permissions.
- Bare repository initialization.
- Repository listing.
- Repository settings.

Acceptance criteria:

An authenticated user can create a repository, and the repository page and bare repository are available after a restart. Server-side authorization prevents users from creating repositories under owners they do not control or accessing another user's private repository.

### Phase 2 — Git Transport

Implement:

- Smart HTTP discovery.
- Upload-pack.
- Receive-pack.
- Authentication.
- Authorization.
- Packfile processing.
- Fetch.
- Push.
- Ref updates.
- Repository locking.
- SSH transport as a distinct transport slice; it must not be used to mask a failing HTTP implementation.

HTTP acceptance criteria:

A standard Git client can push commits over HTTP, clone the repository, and fetch a subsequent update. Verify repository contents and references after each operation.

SSH acceptance criteria:

A standard Git client can clone, fetch, and push over SSH using a registered key, with the same server-side authorization and audit behavior as HTTP. SSH is a separate gate and is not required to pass the initial HTTP milestone.

This phase is a critical milestone. Do not proceed to a large collection of secondary features while Git transport is still nonfunctional.

### Phase 3 — Code Browser

Implement:

- Repository tree.
- File viewing.
- Raw files.
- README rendering.
- Syntax highlighting.
- Commit history.
- Branches.
- Tags.
- Diffs.
- File history.
- Blame.

Acceptance criteria:

An authorized user can browse repository files and commit history through the web interface. Private repository content is not visible to an unauthorized user.

### Phase 4 — Collaboration

Implement:

- Organizations.
- Teams.
- Issues.
- Labels.
- Milestones.
- Comments.
- Pull requests.
- Code reviews.
- Merge operations.
- Branch protection.
- Notifications.

Acceptance criteria:

Users can collaborate through issues and pull requests with server-enforced permissions.

### Phase 5 — Advanced Git Features

Implement:

- Git LFS.
- Repository migration.
- Mirroring.
- Backup and restore.
- Garbage collection.
- Repository integrity checks.
- Advanced branch protection.

Acceptance criteria:

Each enabled operation has an integration test covering its persistent effects and failure handling. Backup and restore are verified against a repository containing branches, tags, and commits; integrity checks do not modify repository state.

### Phase 6 — Integrations and Ecosystem

Implement incrementally:

- Webhooks.
- Releases.
- Package registries.
- CI/CD workflows.
- Isolated runners.
- Build artifacts.
- External integrations.

Acceptance criteria:

Each enabled integration has relevant protocol or contract tests and documented authentication, authorization, retry, and failure behavior. CI jobs execute outside the privileged application process with the isolation controls in Section 14 verified before untrusted workflows are enabled.

### Phase 7 — Production Readiness

Implement:

- Performance profiling.
- Security auditing.
- Observability.
- Operational metrics.
- Structured logging.
- Backup verification.
- Recovery testing.
- Deployment documentation.
- Upgrade and migration procedures.

Acceptance criteria:

A documented deployment can be installed and upgraded from a supported prior version, backups can be restored in a recovery exercise, and operational health and failure signals are observable.

---

## 22. AI Coding Agent Operating Instructions

You are the primary development agent responsible for building GitFerrum.

Follow these rules throughout the project.

### Rule 1 — Inspect before modifying

Before changing files:

- Inspect the existing implementation.
- Read relevant framework documentation.
- Understand the current project conventions.
- Identify the smallest appropriate change.

Do not overwrite existing starter-kit functionality unnecessarily.

### Rule 2 — Follow Laravel Rust

All backend functionality must use the installed Laravel Rust framework and its established conventions.

Do not use PHP Laravel documentation as a substitute for Rust framework documentation.

Do not invent methods, traits, macros, or APIs.

### Rule 3 — Preserve the starter kit

Do not restructure the project without a concrete reason.

New modules must fit into the existing application structure.

### Rule 4 — Verify dependencies

Before adding a dependency:

- Check whether the functionality already exists.
- Check compatibility with the current Rust toolchain.
- Check the crate's maintenance status.
- Check licensing.
- Check API stability.
- Avoid unnecessary dependencies.

### Rule 5 — Verify gitoxide capabilities

Do not assume every Git server operation is implemented by gitoxide.

Verify actual APIs and limitations for:

- Object database.
- References.
- Packfiles.
- Upload-pack.
- Receive-pack.
- Fetch.
- Push.
- SSH integration.

Document unsupported capabilities and propose a technically sound implementation.

Never silently fall back to invoking the system Git executable.

### Rule 6 — Build working features

Do not create superficial placeholder implementations.

A feature is not complete merely because:

- A route exists.
- A button is visible.
- A database table exists.
- An endpoint returns HTTP 200.
- A mocked response looks correct.

Implement the complete backend behavior, authorization, persistence, error handling, and tests.

### Rule 7 — Keep changes focused

Implement one coherent feature at a time.

Avoid:

- Premature abstraction.
- Unnecessary generic frameworks.
- Duplicate service layers.
- Excessive directory nesting.
- Large unrelated refactors.
- Unnecessary microservices.

### Rule 8 — Test continuously

After each meaningful implementation:

1. Run formatting.
2. Run relevant tests.
3. Run compilation checks.
4. Run frontend checks where relevant.
5. Inspect errors.
6. Fix regressions.
7. Report what was actually verified.

Do not claim tests passed unless they were executed successfully.

### Rule 9 — Maintain documentation

Maintain:

- Architecture documentation.
- Development setup.
- Database design.
- Git storage design.
- Git protocol design.
- Security decisions.
- API documentation.
- Operational documentation.
- Known limitations.

Update documentation when implementation decisions change.

### Rule 10 — Report progress accurately

At the end of each task, report:

- What was implemented.
- Which files or modules changed.
- Which tests were run.
- Which tests passed or failed.
- Known limitations.
- The next concrete task.

Do not claim unfinished functionality is complete.

---

## 23. Initial Implementation Assignment

Start with Phase 0 and follow the roadmap gates. Do not skip ahead to the complete feature set or treat the entire initial usable release as one implementation task.

The first usable release is a sequence of vertical slices:

1. **Phase 0:** Validate the actual generated Laravel Rust starter kit, record the installed versions and verified Git capabilities, and clear the framework/protocol feasibility gate.
2. **Phase 1:** Implement authentication, repository metadata, authorization, and bare repository initialization.
3. **Phase 2 HTTP gate:** Implement authenticated and authorized Git Smart HTTP push, clone, and fetch using a standard Git client.
4. **Phase 3:** Implement authorized repository and commit browsing in the generated Inertia frontend.

SSH is a separate Phase 2 transport slice. It may follow the HTTP gate without blocking the Phase 3 browser slice, but must pass its own acceptance criteria before production readiness.

### Phase 2 HTTP acceptance test

Run this workflow against a running development instance and a non-production test account. Replace the illustrative host with the configured development host, and provide credentials through a Git credential helper or equivalent secure mechanism; never embed credentials in the remote URL.

```bash
# Create a local repository
mkdir gitferrum-test
cd gitferrum-test

git init
git branch -M main

git config user.name "Developer"
git config user.email "developer@example.com"

echo "# GitFerrum" > README.md

git add README.md
git commit -m "Initial commit"
initial_commit=$(git rev-parse HEAD)

# Push to GitFerrum
git remote add origin https://gitferrum.test/user/gitferrum-test.git
git push -u origin main

# Clone from GitFerrum
cd ..
git clone https://gitferrum.test/user/gitferrum-test.git cloned-repository
test "$(git -C cloned-repository rev-parse HEAD)" = "$initial_commit"

# Push a subsequent update, then fetch it from the clone
cd gitferrum-test
echo "Second commit" >> README.md
git add README.md
git commit -m "Add follow-up change"
updated_commit=$(git rev-parse HEAD)
git push

cd ../cloned-repository
git fetch origin
test "$(git rev-parse origin/main)" = "$updated_commit"
test "$(git show origin/main:README.md)" = "$(printf '# GitFerrum\nSecond commit')"
```

The host above is illustrative and must be replaced with the running development host. The acceptance test passes only when the initial clone matches the first pushed commit and the fetched remote-tracking branch matches the follow-up commit and file contents. A successful HTTP gate proves Git transport behavior; it does not by itself complete Phases 1 or 3 or make GitFerrum production-ready.

---

## 24. Definition of Done

A feature is complete only when:

- It follows Laravel Rust conventions.
- It is integrated into the existing application.
- It has appropriate database persistence.
- It enforces authorization.
- It handles errors correctly.
- It has tests.
- It does not introduce known security regressions.
- Its frontend behavior is functional where applicable.
- Its documentation is updated.
- It has been verified in the running application where practical.

**Final architectural principle:** GitFerrum is one Laravel Rust application with a modular internal architecture. Gitoxide is an integrated Git engine dependency, not a separate service. The official Laravel Rust starter kit remains the source of truth for project structure and framework conventions.