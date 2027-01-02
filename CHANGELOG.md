# Changelog

All notable changes to GitFerrum are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

### Added

- Unified CI/CD pipeline: build once per architecture (x86_64 and aarch64 musl), publish GitHub release artifacts, then build multi-arch Docker images (amd64 + arm64) with per-architecture caching and reuse of the prebuilt binaries.

- Laravel for Rust application scaffold with welcome and error pages, Inertia + React + TypeScript + Tailwind frontend, and PostgreSQL database.
- Git repositories with smart HTTP transport (upload-pack, receive-pack), protocol v0/v1 fallback, and an in-browser code browser and file editor.
- Git over SSH: clone, fetch, and push authenticated by account keys and repository deploy keys, enforcing the same rules as HTTP.
- Git LFS batch, upload, and download endpoints with per-repository storage quotas and `lfs:prune`.
- Repository lifecycle: rename, fork, transfer, topics, deploy keys, pull mirrors from local bare repositories, and `repo:import`.
- Maintenance commands: `repo:repack`, `repo:prune`, `integrity:check`, `backup:create`/`verify`/`restore`, and `backup:exercise`.
- Pull requests with mergeability checks, merge/rebase merge, approvals and change requests, inline diff review comments and threads, reviewer requests, commit statuses, required status checks, and timelines.
- Issues, comments, labels, milestones, issue templates, emoji reactions, discussions, and a per-repository wiki.
- Mentions and cross-references with link safety and notifications.
- Releases with notes attached to tags, plus release announcements to watchers.
- Organizations: profiles, owners, members, teams with repository grants, organization-owned repositories, invitations, activity feed, and dashboard counts.
- Social features: stars, watches, follows, activity feeds, and email notifications.
- Admin area with audit log, background job monitoring, site settings, organization administration, personal access token management, system health page, and per-repository storage quota.
- Authentication: email verification, password reset, TOTP two-factor authentication with recovery codes, GitHub and Google OAuth sign-in, and account deletion with anonymization.
- Registries per repository: Cargo sparse registry, npm registry, Composer v2 repository, generic package registry, and Docker Registry HTTP API v2 container registry.
- Webhooks with signatures, delivery recording, retries, and `webhooks:retry`.
- CI workflows: workflow definitions, runs, external runners, push- and schedule-triggered runs, artifact uploads, an external dispatch API, and a bundled sandboxed runner.
- Rate limiting for auth, API, and Git HTTP endpoints; `/metrics` counters, request latency histogram, and access-log middleware.
- Optional S3 storage for registry, package, and workflow-artifact blobs when `AWS_BUCKET` is set.
- Deployment pipeline that ships `main` to imrnes as a systemd service behind a reverse proxy.
- Unified release pipeline (`release.yml`): validates the `v*` tag against `Cargo.toml`, builds static musl binaries for amd64 and arm64, uploads `GitFerrum-linux-<arch>.tar.gz` archives to GitHub Releases, and publishes multi-arch `ghcr.io/mytheclipse/gitferrum:<version>` and `:latest` images.
- Alpine 3.21 runtime `Dockerfile` that packages the prebuilt static musl binary with `ca-certificates`, a non-root user, a persistent storage volume, and a `/up` healthcheck.
- PWA web manifest and `BrandMark` component.

### Changed

- CI and deployment now build the release binary as a static musl target, so imrnes runs a self-contained binary without glibc assumptions.
- Release builds keep panic unwinding (required by `laravel-rust`'s `catch_unwind` error handling) and use `opt-level=z` to keep the musl binary and Docker image small.
- Rebuilt the frontend on a semantic design-token system.
- Upgraded `laravel-rust` from 0.3.0 to 0.4.0.
- Repository URL matching is case-insensitive.
- Closing registration also closes social sign-up and the register page.

### Fixed

- Rate limit tests freeze time so results are deterministic.
- Deployment runs migrations from the release directory and uses the same `DATABASE_URL` as CI.
- `vite-plus` 1.11.1 is aligned with `vite-plus-core` 8.4.4001 so the dependabot bump no longer fails the Frontend check.
