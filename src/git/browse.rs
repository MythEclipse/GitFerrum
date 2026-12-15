use std::collections::HashMap;

use gix::bstr::ByteSlice;
use gix::hash::ObjectId;
use gix::object::tree::EntryKind;
use serde::Serialize;

use super::error::GitError;

/// Files up to this size are shown in the browser; larger blobs link to the raw download instead.
pub const MAX_DISPLAYED_BLOB: usize = 512 * 1024;

fn text(bytes: &[u8]) -> String {
    bytes.to_str_lossy().into_owned()
}

fn is_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(8000).any(|byte| *byte == 0)
}

/// Normalizes a user-supplied path inside a tree. Returns `None` for anything that could escape
/// the tree or isn't a plain relative path.
pub fn normalize_path(path: &str) -> Option<String> {
    if path.len() > 4096 || path.starts_with('/') || path.contains('\\') || path.contains('\0') {
        return None;
    }

    let mut components = Vec::new();
    for component in path.split('/') {
        if component.is_empty() || component == "." {
            continue;
        }
        if component == ".." {
            return None;
        }
        components.push(component);
    }

    Some(components.join("/"))
}

fn components(path: &str) -> Vec<&str> {
    if path.is_empty() {
        Vec::new()
    } else {
        path.split('/').collect()
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct SignatureInfo {
    pub name: String,
    pub email: String,
    pub time: i64,
}

#[derive(Serialize, Clone, Debug)]
pub struct CommitInfo {
    pub id: String,
    pub short_id: String,
    pub title: String,
    pub message: String,
    pub author: SignatureInfo,
    pub committer: SignatureInfo,
    pub parents: Vec<String>,
    pub tree: String,
}

fn signature(repo: &gix::Repository, id: ObjectId) -> Result<Option<SignatureInfo>, GitError> {
    let Ok(commit) = repo.find_commit(id) else {
        return Ok(None);
    };
    let author = commit.author()?;
    let time = author.time().map(|time| time.seconds).unwrap_or(0);

    Ok(Some(SignatureInfo {
        name: text(author.name.trim()),
        email: text(author.email.trim()),
        time,
    }))
}

pub fn commit_info(repo: &gix::Repository, id: ObjectId) -> Result<Option<CommitInfo>, GitError> {
    let Ok(commit) = repo.find_commit(id) else {
        return Ok(None);
    };
    let message = text(commit.message_raw_sloppy());
    let author = commit.author()?;
    let committer = commit.committer()?;

    let signature = |signature: gix::actor::SignatureRef<'_>| SignatureInfo {
        name: text(signature.name.trim()),
        email: text(signature.email.trim()),
        time: signature.time().map(|time| time.seconds).unwrap_or(0),
    };

    Ok(Some(CommitInfo {
        id: id.to_string(),
        short_id: id.to_hex_with_len(7).to_string(),
        title: message.lines().next().unwrap_or_default().to_owned(),
        message,
        author: signature(author),
        committer: signature(committer),
        parents: commit.parent_ids().map(|parent| parent.detach().to_string()).collect(),
        tree: commit.tree_id()?.detach().to_string(),
    }))
}

/// Commits reachable from `tip`, newest first, skipping `offset` commits and returning at most
/// `limit` together with whether more remain.
pub fn history(
    repo: &gix::Repository,
    tip: ObjectId,
    offset: usize,
    limit: usize,
) -> Result<(Vec<CommitInfo>, bool), GitError> {
    let walk = repo.rev_walk([tip]).all()?;
    let mut commits = Vec::new();
    let mut has_more = false;

    for (index, info) in walk.enumerate() {
        let info = info?;
        if index < offset {
            continue;
        }
        if commits.len() == limit {
            has_more = true;
            break;
        }
        if let Some(commit) = commit_info(repo, info.id)? {
            commits.push(commit);
        }
    }

    Ok((commits, has_more))
}

#[derive(Serialize, Clone, Debug)]
pub struct Node {
    pub name: String,
    pub path: String,
    pub kind: &'static str,
    pub oid: String,
    pub mode: &'static str,
}

#[derive(Serialize, Clone, Debug)]
pub struct Directory {
    pub path: String,
    pub entries: Vec<Node>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FileContent {
    pub path: String,
    pub name: String,
    pub oid: String,
    pub size: usize,
    pub binary: bool,
    pub truncated: bool,
    pub content: String,
    pub mode: &'static str,
}

pub enum Lookup {
    Directory(Directory),
    File(FileContent),
    Missing,
}

fn mode_name(kind: EntryKind) -> &'static str {
    match kind {
        EntryKind::Tree => "directory",
        EntryKind::Commit => "submodule",
        EntryKind::Link => "symlink",
        EntryKind::Blob | EntryKind::BlobExecutable => "file",
    }
}

fn find_entry<'repo>(tree: &gix::Tree<'repo>, name: &str) -> Result<Option<gix::object::tree::Entry<'repo>>, GitError> {
    for entry in tree.iter() {
        let entry = entry?;
        if entry.filename().as_bytes() == name.as_bytes() {
            return Ok(Some(entry.to_owned()));
        }
    }

    Ok(None)
}

/// Walks to the object at `path` within `commit`, following only trees.
fn resolve<'repo>(
    repo: &'repo gix::Repository,
    commit: ObjectId,
    path: &str,
) -> Result<Option<Resolved<'repo>>, GitError> {
    let tree_id = repo.find_commit(commit)?.tree_id()?.detach();
    let mut current = repo.find_tree(tree_id)?;
    let parts = components(path);

    for (index, part) in parts.iter().enumerate() {
        let Some(entry) = find_entry(&current, part)? else {
            return Ok(None);
        };
        let is_last = index + 1 == parts.len();
        match entry.mode().kind() {
            EntryKind::Tree => {
                if is_last {
                    return Ok(Some(Resolved::Tree(repo.find_tree(entry.object_id())?)));
                }
                current = repo.find_tree(entry.object_id())?;
            }
            EntryKind::Commit => {
                return Ok(Some(Resolved::Submodule(entry.object_id())));
            }
            kind if is_last => {
                return Ok(Some(Resolved::Blob {
                    id: entry.object_id(),
                    kind,
                }));
            }
            _ => return Ok(None),
        }
    }

    Ok(None)
}

pub enum Resolved<'repo> {
    Tree(gix::Tree<'repo>),
    Blob { id: ObjectId, kind: EntryKind },
    Submodule(ObjectId),
}

/// Lists the directory at `path`, or returns the file there. `Missing` covers both an unknown
/// path and an invalid one.
pub fn lookup(repo: &gix::Repository, commit: ObjectId, path: &str) -> Result<Lookup, GitError> {
    let Some(path) = normalize_path(path) else {
        return Ok(Lookup::Missing);
    };

    if path.is_empty() {
        let tree_id = repo.find_commit(commit)?.tree_id()?.detach();
        let tree = repo.find_tree(tree_id)?;
        return Ok(Lookup::Directory(directory_from("", &tree)?));
    }

    let Some(resolved) = resolve(repo, commit, &path)? else {
        return Ok(Lookup::Missing);
    };

    match resolved {
        Resolved::Tree(tree) => Ok(Lookup::Directory(directory_from(&path, &tree)?)),
        Resolved::Blob { id, kind } => Ok(Lookup::File(read_file(repo, &path, id, mode_name(kind))?)),
        Resolved::Submodule(id) => Ok(Lookup::File(FileContent {
            path: path.clone(),
            name: path.rsplit('/').next().unwrap_or_default().to_owned(),
            oid: id.to_string(),
            size: 0,
            binary: false,
            truncated: false,
            content: format!("Submodule commit {id}\n"),
            mode: "submodule",
        })),
    }
}

fn directory_from(path: &str, tree: &gix::Tree<'_>) -> Result<Directory, GitError> {
    let mut entries = Vec::new();
    for entry in tree.iter() {
        let entry = entry?;
        let name = text(entry.filename());
        let child_path = if path.is_empty() {
            name.clone()
        } else {
            format!("{path}/{name}")
        };
        entries.push(Node {
            path: child_path,
            name,
            kind: mode_name(entry.mode().kind()),
            oid: entry.object_id().to_string(),
            mode: mode_name(entry.mode().kind()),
        });
    }

    entries.sort_by(|a, b| {
        (a.kind != "directory", a.name.to_lowercase()).cmp(&(b.kind != "directory", b.name.to_lowercase()))
    });

    Ok(Directory {
        path: path.to_owned(),
        entries,
    })
}

fn read_file(repo: &gix::Repository, path: &str, id: ObjectId, mode: &'static str) -> Result<FileContent, GitError> {
    let mut blob = repo.find_blob(id)?;
    let data = blob.take_data();
    let size = data.len();
    let binary = is_binary(&data);
    let truncated = size > MAX_DISPLAYED_BLOB;
    let content = if binary || truncated {
        String::new()
    } else {
        text(&data)
    };

    Ok(FileContent {
        path: path.to_owned(),
        name: path.rsplit('/').next().unwrap_or_default().to_owned(),
        oid: id.to_string(),
        size,
        binary,
        truncated,
        content,
        mode,
    })
}

/// Reads the raw bytes of the blob at `path`, for downloads.
pub fn read_raw(repo: &gix::Repository, commit: ObjectId, path: &str) -> Result<Option<(String, Vec<u8>)>, GitError> {
    let Some(path) = normalize_path(path) else {
        return Ok(None);
    };
    let Some(Resolved::Blob { id, .. }) = resolve(repo, commit, &path)? else {
        return Ok(None);
    };
    let mut blob = repo.find_blob(id)?;

    Ok(Some((path, blob.take_data())))
}

/// The object id of the blob or tree at `path` in `commit`, if it exists.
pub fn blob_id_at(repo: &gix::Repository, commit: ObjectId, path: &str) -> Result<Option<ObjectId>, GitError> {
    let Some(path) = normalize_path(path) else {
        return Ok(None);
    };
    let Some(resolved) = resolve(repo, commit, &path)? else {
        return Ok(None);
    };

    Ok(match resolved {
        Resolved::Tree(tree) => Some(tree.id),
        Resolved::Blob { id, .. } | Resolved::Submodule(id) => Some(id),
    })
}

/// Commits that changed the file at `path`, newest first.
pub fn file_history(
    repo: &gix::Repository,
    tip: ObjectId,
    path: &str,
    offset: usize,
    limit: usize,
) -> Result<(Vec<CommitInfo>, bool), GitError> {
    let Some(path) = normalize_path(path) else {
        return Ok((Vec::new(), false));
    };
    let mut commits = Vec::new();
    let mut has_more = false;
    let mut seen = 0usize;
    let mut cache: HashMap<ObjectId, Option<ObjectId>> = HashMap::new();

    let mut blob_at = |commit: ObjectId| -> Result<Option<ObjectId>, GitError> {
        if let Some(cached) = cache.get(&commit) {
            return Ok(*cached);
        }
        let blob = blob_id_at(repo, commit, &path)?;
        cache.insert(commit, blob);

        Ok(blob)
    };

    for info in repo.rev_walk([tip]).all()? {
        let info = info?;
        let current = blob_at(info.id)?;
        let parents: Vec<ObjectId> = info.parent_ids().map(|parent| parent.detach()).collect();
        let changed = if parents.is_empty() {
            true
        } else {
            let mut changed = false;
            for parent in parents {
                if blob_at(parent)? != current {
                    changed = true;
                    break;
                }
            }
            changed
        };
        if !changed {
            continue;
        }
        if seen < offset {
            seen += 1;
            continue;
        }
        if commits.len() == limit {
            has_more = true;
            break;
        }
        if let Some(commit) = commit_info(repo, info.id)? {
            commits.push(commit);
        }
        seen += 1;
    }

    Ok((commits, has_more))
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: &'static str,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub content: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Hunk {
    pub header: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FileChange {
    pub path: String,
    pub change: &'static str,
    pub binary: bool,
    pub old_oid: Option<String>,
    pub new_oid: Option<String>,
    pub additions: usize,
    pub deletions: usize,
    pub hunks: Vec<Hunk>,
}

/// The changes introduced by `new` relative to `old` (or the empty tree for a root commit).
pub fn diff_commits(repo: &gix::Repository, old: Option<ObjectId>, new: ObjectId) -> Result<Vec<FileChange>, GitError> {
    let new_tree = repo.find_object(new)?.peel_to_tree()?;
    let old_tree = match old {
        Some(id) => Some(repo.find_object(id)?.peel_to_tree()?),
        None => None,
    };

    let changes = repo.diff_tree_to_tree(old_tree.as_ref(), Some(&new_tree), None)?;
    let mut files = Vec::new();

    for change in changes {
        use gix::object::tree::diff::ChangeDetached;
        let (path, kind, old_id, new_id) = match change {
            ChangeDetached::Addition { location, id, .. } => (text(&location), "added", None, Some(id)),
            ChangeDetached::Deletion { location, id, .. } => (text(&location), "deleted", Some(id), None),
            ChangeDetached::Modification {
                location,
                previous_id,
                id,
                ..
            } => (text(&location), "modified", Some(previous_id), Some(id)),
            ChangeDetached::Rewrite {
                source_location,
                source_id,
                location,
                id,
                copy,
                ..
            } => (
                format!("{} → {}", text(&source_location), text(&location)),
                if copy { "copied" } else { "renamed" },
                Some(source_id),
                Some(id),
            ),
        };

        let old_data = blob_data(repo, old_id);
        let new_data = blob_data(repo, new_id);
        let binary = old_data.as_deref().is_some_and(is_binary) || new_data.as_deref().is_some_and(is_binary);

        let old_text = if binary {
            None
        } else {
            old_data.as_deref().map(text).map(|s| s.to_owned())
        };
        let new_text = if binary {
            None
        } else {
            new_data.as_deref().map(text).map(|s| s.to_owned())
        };

        let (hunks, additions, deletions) = if binary {
            (Vec::new(), 0, 0)
        } else {
            line_diff(old_text.as_deref().unwrap_or(""), new_text.as_deref().unwrap_or(""))
        };

        files.push(FileChange {
            path,
            change: kind,
            binary,
            old_oid: old_id.map(|id| id.to_string()),
            new_oid: new_id.map(|id| id.to_string()),
            additions,
            deletions,
            hunks,
        });
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(files)
}

fn blob_data(repo: &gix::Repository, id: Option<ObjectId>) -> Option<Vec<u8>> {
    let id = id?;
    repo.find_blob(id).ok().map(|mut blob| blob.take_data())
}

/// Line-level diff as hunks with three lines of context, using Myers' O(ND) algorithm.
fn line_diff(old: &str, new: &str) -> (Vec<Hunk>, usize, usize) {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();

    if old_lines.len() * new_lines.len() > 4_000_000 {
        let hunks = vec![
            Hunk {
                header: format!("@@ -1,{} +0,0 @@", old_lines.len()),
                lines: old_lines
                    .iter()
                    .enumerate()
                    .map(|(index, line)| DiffLine {
                        kind: "delete",
                        old_line: Some(index as u32 + 1),
                        new_line: None,
                        content: (*line).to_owned(),
                    })
                    .collect(),
            },
            Hunk {
                header: format!("@@ -0,0 +1,{} @@", new_lines.len()),
                lines: new_lines
                    .iter()
                    .enumerate()
                    .map(|(index, line)| DiffLine {
                        kind: "add",
                        old_line: None,
                        new_line: Some(index as u32 + 1),
                        content: (*line).to_owned(),
                    })
                    .collect(),
            },
        ];
        return (hunks, new_lines.len(), old_lines.len());
    }

    let ops = myers(&old_lines, &new_lines);
    let hunks = hunks(&ops, 3);
    let additions = ops.iter().filter(|op| op.kind == OpKind::Insert).count();
    let deletions = ops.iter().filter(|op| op.kind == OpKind::Delete).count();

    (hunks, additions, deletions)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OpKind {
    Equal,
    Delete,
    Insert,
}

struct Op<'a> {
    kind: OpKind,
    line: &'a str,
    old_line: Option<u32>,
    new_line: Option<u32>,
}

fn myers<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<Op<'a>> {
    let (n, m) = (old.len(), new.len());
    let max = n + m;
    if max == 0 {
        return Vec::new();
    }

    let offset = max as isize;
    let mut v = vec![0isize; 2 * max + 1];
    let mut trace: Vec<Vec<isize>> = Vec::new();
    let mut final_d = 0;

    'outer: for d in 0..=max as isize {
        trace.push(v.clone());
        let mut k = -d;
        while k <= d {
            let idx = (k + offset) as usize;
            let mut x = if k == -d || (k != d && v[idx - 1] < v[idx + 1]) {
                v[idx + 1]
            } else {
                v[idx - 1] + 1
            };
            let mut y = x - k;
            while (x as usize) < n && (y as usize) < m && old[x as usize] == new[y as usize] {
                x += 1;
                y += 1;
            }
            v[idx] = x;
            if x as usize >= n && y as usize >= m {
                final_d = d;
                break 'outer;
            }
            k += 2;
        }
    }

    // Walk back through the saved frontiers to recover the edit script.
    let mut ops = Vec::new();
    let mut x = n as isize;
    let mut y = m as isize;

    for (d, v) in (0..=final_d).rev().map(|d| (d, &trace[d as usize])) {
        let k = x - y;
        let idx = (k + offset) as usize;
        let previous_k = if k == -d || (k != d && v[idx - 1] < v[idx + 1]) {
            k + 1
        } else {
            k - 1
        };
        let previous_x = v[(previous_k + offset) as usize];
        let previous_y = previous_x - previous_k;

        while x > previous_x && y > previous_y {
            x -= 1;
            y -= 1;
            ops.push(Op {
                kind: OpKind::Equal,
                line: old[x as usize],
                old_line: None,
                new_line: None,
            });
        }
        if d > 0 {
            if x == previous_x {
                y -= 1;
                ops.push(Op {
                    kind: OpKind::Insert,
                    line: new[y as usize],
                    old_line: None,
                    new_line: None,
                });
            } else {
                x -= 1;
                ops.push(Op {
                    kind: OpKind::Delete,
                    line: old[x as usize],
                    old_line: None,
                    new_line: None,
                });
            }
        }
    }
    ops.reverse();

    let mut old_line = 0u32;
    let mut new_line = 0u32;
    for op in &mut ops {
        match op.kind {
            OpKind::Equal => {
                old_line += 1;
                new_line += 1;
                op.old_line = Some(old_line);
                op.new_line = Some(new_line);
            }
            OpKind::Delete => {
                old_line += 1;
                op.old_line = Some(old_line);
            }
            OpKind::Insert => {
                new_line += 1;
                op.new_line = Some(new_line);
            }
        }
    }

    ops
}

fn hunks(ops: &[Op<'_>], context: usize) -> Vec<Hunk> {
    let changed: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter(|(_, op)| op.kind != OpKind::Equal)
        .map(|(index, _)| index)
        .collect();
    let mut result: Vec<Hunk> = Vec::new();
    let mut cursor = 0;

    while cursor < changed.len() {
        let start = changed[cursor].saturating_sub(context);
        let mut end = (changed[cursor] + context).min(ops.len() - 1);
        let mut next = cursor + 1;
        while next < changed.len() && changed[next].saturating_sub(context) <= end + 1 {
            end = (changed[next] + context).min(ops.len() - 1);
            next += 1;
        }
        cursor = next;

        let slice = &ops[start..=end];
        let old_before = ops[..start].iter().filter(|op| op.kind != OpKind::Insert).count() as u32;
        let new_before = ops[..start].iter().filter(|op| op.kind != OpKind::Delete).count() as u32;
        let old_count = slice.iter().filter(|op| op.kind != OpKind::Insert).count() as u32;
        let new_count = slice.iter().filter(|op| op.kind != OpKind::Delete).count() as u32;
        let old_start = if old_count == 0 { old_before } else { old_before + 1 };
        let new_start = if new_count == 0 { new_before } else { new_before + 1 };

        result.push(Hunk {
            header: format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@"),
            lines: slice
                .iter()
                .map(|op| DiffLine {
                    kind: match op.kind {
                        OpKind::Equal => "context",
                        OpKind::Delete => "delete",
                        OpKind::Insert => "add",
                    },
                    old_line: op.old_line,
                    new_line: op.new_line,
                    content: op.line.to_owned(),
                })
                .collect(),
        });
    }

    result
}

#[derive(Serialize, Clone, Debug)]
pub struct BlameLine {
    pub line: u32,
    pub commit: String,
    pub short_id: String,
    pub author: String,
    pub time: i64,
    pub content: String,
}

/// Blames each line of the file at `path` in `commit`.
pub fn blame(repo: &gix::Repository, commit: ObjectId, path: &str) -> Result<Option<Vec<BlameLine>>, GitError> {
    let Some(path) = normalize_path(path) else {
        return Ok(None);
    };
    let outcome = repo.blame_file(
        path.as_bytes().as_bstr(),
        commit,
        gix::repository::blame_file::Options::default(),
    )?;

    let content = text(&outcome.blob);
    let lines: Vec<&str> = content.lines().collect();
    let mut authors: HashMap<ObjectId, (String, i64)> = HashMap::new();
    let mut result = Vec::new();

    for entry in &outcome.entries {
        let (author, time) = match authors.get(&entry.commit_id) {
            Some(found) => found.clone(),
            None => {
                let signature = signature(repo, entry.commit_id)?
                    .map(|signature| (signature.name, signature.time))
                    .unwrap_or_default();
                authors.insert(entry.commit_id, signature.clone());
                signature
            }
        };
        for offset in 0..entry.len.get() {
            let index = entry.start_in_blamed_file + offset;
            result.push(BlameLine {
                line: index + 1,
                commit: entry.commit_id.to_string(),
                short_id: entry.commit_id.to_hex_with_len(7).to_string(),
                author: author.clone(),
                time,
                content: lines.get(index as usize).unwrap_or(&"").to_string(),
            });
        }
    }

    Ok(Some(result))
}
