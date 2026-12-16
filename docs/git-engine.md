# Git engine

The Git engine is built on `gix` 0.91.0 (plus `gix-pack` 0.78.0) and lives in `src/git/`.

## Storage

Bare repositories live under `GIT_STORAGE_PATH` (default `storage/repositories`):

```
storage/repositories/
├── users/{owner_id}/{repository_id}.git/
└── locks/{owner_id}-{repository_id}.lock
```

The path uses database ids only, so renames or ownership changes never move the directory.
`engine::init_bare` creates the repository and points `HEAD` at `refs/heads/main`, matching the
`default_branch` column. The database row holds metadata (visibility, description, default
branch, collaborators); Git objects and refs remain authoritative in storage.

## Verified gix capabilities

Phase 0 recorded the APIs this code relies on, all verified against the installed sources:

| Capability | API used |
| --- | --- |
| Init / open / remove | `gix::init_bare`, `gix::open`, `std::fs::remove_dir_all` |
| Object lookup | `Repository::find_object`, `find_commit`, `find_tree`, `find_blob` |
| Object writing | `Repository::write_blob`, `write_object` |
| Revision resolution | `Repository::rev_parse_single`, `Object::peel_to_commit` |
| Reference listing | `Repository::references().all()`, `Reference::peel_to_id` |
| Reference updates | `Repository::edit_reference`, `RefEdit::{update, delete}` |
| History walking | `Repository::rev_walk`, `revision::walk::Platform` |
| Tree diff | `Repository::diff_tree_to_tree` → `gix_diff::tree_with_rewrites::Change` |
| Line diff | local Myers implementation in `browse::line_diff` (the `gix` `blob-diff` feature is enabled but unused) |
| Blame | `Repository::blame_file` |
| Pack reading | `gix_pack::data::output::count::objects`, `entry::iter_from_counts`, `FromEntriesIter` |
| Pack indexing | `gix_pack::Bundle::write_to_directory` (with `.keep` file until refs are updated) |

What gitoxide does **not** provide, and what was built here natively in Rust:

- **Server-side Smart HTTP protocol** (upload-pack/receive-pack over HTTP). `gix` has client and
  plumbing, but no server; `transport/` implements pkt-line framing, protocol v2 `ls-refs` and
  `fetch`, pack building, receive-pack command parsing, ref validation, and the status report.
- **Pack assembly from a chosen object set** (`pack::build_pack`, reachability with
  `reachable`/`reachable_missing`), so a fetch sends only what the client lacks.
- **Unified hunks** (`browse::line_diff`): Myers O(ND) diff with 3 lines of context; diffs over
  4M line pairs fall back to a delete-block/add-block view to bound memory.

No system `git` binary is invoked anywhere.

## Smart HTTP endpoints

```
GET  /{owner}/{repository}.git/info/refs?service=git-upload-pack|git-receive-pack
POST /{owner}/{repository}.git/git-upload-pack
POST /{owner}/{repository}.git/git-receive-pack
```

The route parameter is the path segment including `.git`; the handler strips the suffix and
looks the repository up by `owner` username and repository name.

- **info/refs, upload-pack**: serves the protocol v2 capability advertisement. A client that
  doesn't ask for v2 (`Git-Protocol: version=2`) gets `400` telling it to enable protocol v2 —
  v0 advertisement is not implemented for upload-pack. Advertised capabilities: `ls-refs=unborn`,
  `fetch=wait-for-done`, `object-format=sha1`, `agent=gitferrum/<version>`.
- **upload-pack POST**: reads pkt-lines: `command=ls-refs` (args `peel`, `symrefs`, `unborn`,
  `ref-prefix <p>`) or `command=fetch` (`want <id>`, `have <id>`, `done`, `include-tag`,
  `thin-pack`, `ofs-delta`, `no-progress`, `wait-for-done`). Without `done` the response is an
  `acknowledgments` section (`ACK` for each have the server has, or `NAK`); with `done` it is a
  `packfile` section sending the pack on side-band channel 1. Unknown arguments are rejected.
- **info/refs, receive-pack**: v0 advertisement of branches and tags with `report-status`,
  `delete-refs`, `side-band-64k`, `quiet`, `ofs-delta`, `object-format=sha1`, `symref=HEAD:...`.
- **receive-pack POST**: parses commands (`<old> <new> <ref>`), validates the ref name (only
  `refs/heads/*` and `refs/tags/*`, Git's naming rules), indexes the pack into
  `objects/pack` with `write_to_directory`, then applies each command:
  - stale `old` value → `ng <ref> stale info`
  - missing target object → `ng <ref> missing necessary objects`
  - branch update that isn't a fast-forward → `ng <ref> non-fast-forward`
  - branch pointing at a non-commit → `ng <ref> a branch must point to a commit`
  - `new` all zeros → delete
  - success → `ok <ref>`
  The report is sent as pkt-lines, framed on side-band channel 1 when the client asked for
  `side-band-64k`. The `.keep` file is removed after the ref updates.
- **Locking**: pushes take an exclusive lock (`locks/{owner_id}-{repository_id}.lock`, 10 s
  wait) around the whole receive-pack so two pushes can't interleave ref updates.
- **Auth**: Basic auth with username + personal access token (preferred) or account password.
  Guest → `401` with `WWW-Authenticate: Basic realm="GitFerrum"`; authenticated without write
  access, archived repository → `403`; hidden repository → `404`.
- **Request limits**: 256 MB body limit, 300 s timeout, `Content-Encoding: gzip` supported.
- **Pushed timestamp**: `repositories.pushed_at` is updated when at least one ref changed.

## Git LFS housekeeping

- Quotas live in `lfs_quotas` (one row per repository, bytes; no row = unlimited) and are edited
  from the repository settings page in MB (`PATCH /{owner}/{repo}/lfs-quota`, admin only,
  audited). The batch response marks objects that would exceed the quota with an error entry
  (code 422) and uploads over it get a 422 without storing anything; an object being replaced
  frees its own bytes first.
- `lfs:prune [--repository ID] [--dry-run]` walks every object reachable from a repository's
  references, reads Git LFS pointer blobs (`version`, `oid sha256:`, `size`), and deletes stored
  objects whose oid no pointer references — both the file under `storage/lfs/` and the
  `lfs_objects` row. `--dry-run` lists them instead.

## Loose-object pruning

`repo:prune [--repository ID] [--dry-run]` (console) deletes loose object files that no
reference reaches:

- `gc::reachable_objects` walks every reference (peeling annotated tags) through commits,
  parents, trees and nested entries; the set is the keep list.
- Loose objects are enumerated from `objects/xx/yyyy…` on disk; each unreachable one is deleted
  and its empty fan-out directory removed. Objects that live in pack files are never touched —
  there is nothing to delete in a pack, so an unreachable packed object simply stays (repacking
  is not implemented yet).
- A dry run lists the unreachable objects (`would remove <oid> from #<id> <name>`) without
  changing anything; a real run reports `removed N unreachable loose object(s) (B bytes)`.

## Integrity checks, backups and restore

- `integrity:check [--repository ID]` (`git::maintenance::check`) resolves every reference and
  walks every reachable object, reading and parsing commits, trees, blobs and tags, and reports
  unreadable refs, missing objects and malformed headers. It never writes to a repository.
- `backup:create <target> [--repository ID]` copies `storage/users/{owner}/{repo}.git` and
  `storage/lfs/{repo}` files into `<target>` using the same relative paths, and writes
  `gitferrum-backup.json` (format 1) listing each file's size and sha256. The target must be
  empty or absent.
- `backup:verify <target>` re-hashes the listed files and reports missing files and size or
  content changes without modifying anything. Manifest paths must be plain relative paths.
- `backup:restore <target>` verifies first, then copies files missing from the storage root,
  skips files whose content already matches, and stops if a destination holds different content.
  Database rows are not part of a backup: restore expects the database to still describe the
  repositories.

## Repository lifecycle on disk

- Storage lives at `storage/repositories/users/{owner_id}/{repository_id}.git`; paths use ids
  only, so renames never move anything.
- Forking (`engine::copy_repository`) copies that directory into the forking user's namespace;
  the new database row gets its own id first and the copy fills its directory. A failed copy
  deletes the row so nothing half-made stays behind.
- Transferring (`engine::move_repository`) renames the directory into the new owner's namespace
  while the repository lock is held, then updates `owner_id`.

## Merging pull requests

`src/git/merge.rs` merges a pull request's source branch into its target branch with gix:

- **Mergeability** (`mergeability`): fast-forward when the target is an ancestor of the source,
  up to date when the source is already contained, unrelated when there is no merge base, and
  otherwise a three-way tree merge (`merge_commits`) reported as `mergeable` or `conflicting`
  with the conflicting paths.
- **Branch protection** (`PushPolicy` in `src/git/transport/receive_pack.rs`): the push handler
  builds it from the repository's protection rows and whether the pusher is an administrator;
  pushes to matching branches are refused per ref (`protected branch: only administrators can
  push`, `protected branch: deletion is not allowed`) while other refs in the same push may
  still succeed. Force-pushes to branches are already refused for every branch.
- **Merge** (`merge`): re-reads both heads under the repository lock, fast-forwards the target
  when it is an ancestor (merge strategy only), otherwise builds the merged tree (or takes the
  source tree for a fast-forward squash) and writes a new commit — two parents for a merge
  commit, one for a squash — then moves the target ref with a `MustExistAndMatch` check so a
  concurrent push makes the merge fail instead of overwriting it. Conflicts are returned as
  `GitError::Conflict(paths)` (HTTP 409 / a validation error in the UI).
- **Rebase merge** replays the source-only commits (oldest first) with `merge_trees` against
  each commit's original parent, so every replayed commit keeps its original author and message,
  gets the merging user as committer, and has one parent. The target moves once to the last
  replayed commit; a conflict in any commit fails the whole rebase with `GitError::Conflict`
  before the target ref changes. When the target is an ancestor of the source and the strategy
  isn't squash, the target just fast-forwards (merge and rebase alike).
- The commit is authored and committed as the user performing the merge (replayed commits keep
  their original author).

`tests/pull_requests.rs` covers fast-forward, merge-commit, squash and rebase results (parents,
messages, authors, tree contents, PR state) plus conflict detection against real gix
repositories; the squash and
fast-forward paths were also run against a live server and checked with `git clone`/`git log`.

## Known protocol limits

- Upload-pack speaks protocol v2 only.
- No shallow clones (`deepen`), no partial clone filters, no `want-ref`, no `sideband-all`, no
  protocol v2 receive-pack.
- Fetch negotiation acknowledges `have` ids in one request and never returns `ready`; clients
  send `done` in a subsequent request. Verified with git 2.x clone/fetch/push.
- Annotated tags are peeled in `ls-refs` when asked, and `include-tag` adds tags pointing into
  the sent set.
- A fetch pack is built in memory and streamed as side-band chunks; very large repositories are
  limited by memory rather than disk.

## Correctness and test coverage

`tests/git_transport.rs` covers pkt-line framing, branch creation, non-fast-forward rejection,
stale-old rejection, branch deletion, `ls-refs`, fetch packfile generation, history walking and
diffing (all on real `gix` repositories built by the test). `tests/git_http.rs` covers the HTTP
surface: v2 advertisement, Basic auth on private repositories, receive-pack advertisement
permissions, `ls-refs` over HTTP, the browser pages over a pushed commit, and path traversal on
`raw`.

The Phase 2 acceptance workflow (push, clone matching the pushed commit, follow-up push,
fetch matching the update and README contents) was run against a live development server with
the standard `git` client, including branch and annotated tag pushes.
