use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use gix::bstr::BString;
use gix::refs::transaction::{PreviousValue, RefEdit};
use gix::refs::{FullName, Target};

use crate::git::engine;
use crate::git::error::GitError;

/// What one mirror sync changed in the target repository.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MirrorReport {
    pub refs_updated: usize,
    pub refs_deleted: usize,
    pub objects_copied: usize,
    /// The source's default branch (from `HEAD` on a remote) when it was learned during the sync.
    pub default_branch: Option<String>,
}

/// Whether `source` names a remote Git URL (anything with a scheme or scp-like `git@host:path`)
/// rather than a local bare repository path.
pub fn is_remote(source: &str) -> bool {
    let source = source.trim();

    source.starts_with("git@") || source.contains("://")
}

/// Whether `source` is a remote URL that can be handed to `git fetch` safely: a supported
/// transport, no whitespace or control characters, and not starting with `-` so it can never be
/// parsed as an option.
pub fn valid_remote(source: &str) -> bool {
    let source = source.trim();
    let allowed = ["https://", "http://", "ssh://", "file://", "git@"];

    !source.is_empty()
        && source.len() <= 4096
        && allowed.iter().any(|prefix| source.starts_with(prefix))
        && !source.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Pulls every branch and tag of `source` into `target`. A remote URL is fetched with the `git`
/// CLI (`refs/heads/*` and `refs/tags/*` force-updated and refs deleted upstream pruned); a local
/// path is synced by copying missing objects and rewriting refs. Either way the target's `HEAD`
/// follows the source's default branch when it is known, or the first source branch when the
/// current default branch disappeared.
pub fn sync(source: &str, target: &gix::Repository) -> Result<MirrorReport, GitError> {
    if is_remote(source) {
        sync_remote(source.trim(), target)
    } else {
        sync_local(Path::new(source.trim()), target)
    }
}

fn sync_local(source_path: &Path, target: &gix::Repository) -> Result<MirrorReport, GitError> {
    let source = gix::open(source_path)?;
    if !source.is_bare() {
        return Err(GitError::invalid("mirror source is not a bare repository"));
    }
    let mut report = MirrorReport {
        objects_copied: copy_objects(source.path(), target.path())?,
        ..MirrorReport::default()
    };

    let mut wanted = BTreeSet::new();
    let mut refs = engine::branches(&source)?;
    refs.extend(engine::tags(&source)?);
    for reference in &refs {
        let name = FullName::try_from(reference.name.as_str()).map_err(|_| GitError::invalid("invalid ref name"))?;
        target.edit_reference(RefEdit::update(
            name,
            Target::Object(reference.target),
            PreviousValue::Any,
            BString::from("mirror sync"),
        ))?;
        wanted.insert(reference.name.clone());
        report.refs_updated += 1;
    }

    let mut existing = engine::branches(target)?;
    existing.extend(engine::tags(target)?);
    for reference in existing {
        if wanted.contains(&reference.name) {
            continue;
        }
        let name = FullName::try_from(reference.name.as_str()).map_err(|_| GitError::invalid("invalid ref name"))?;
        target.edit_reference(RefEdit::delete(name, PreviousValue::Any))?;
        report.refs_deleted += 1;
    }

    let head_ok = target
        .head()
        .ok()
        .and_then(|head| head.referent_name().map(|name| name.as_bstr().to_string()))
        .is_some_and(|name| wanted.contains(&name));
    if !head_ok && let Some(first) = refs.iter().find(|reference| reference.name.starts_with("refs/heads/")) {
        let branch = first.name.trim_start_matches("refs/heads/");
        engine::set_head(target, branch)?;
    }

    Ok(report)
}

fn sync_remote(url: &str, target: &gix::Repository) -> Result<MirrorReport, GitError> {
    if !valid_remote(url) {
        return Err(GitError::invalid("mirror source is not a supported Git URL"));
    }
    let before = ref_map(target)?;
    let default_branch = remote_default_branch(url);

    let git_dir = target.path().to_path_buf();
    let output = Command::new("git")
        .arg("--git-dir")
        .arg(&git_dir)
        .args([
            "-c",
            "http.lowSpeedLimit=1000",
            "-c",
            "http.lowSpeedTime=60",
            "fetch",
            "--prune",
            "--prune-tags",
            "--force",
            "--no-write-fetch-head",
            url,
            "+refs/heads/*:refs/heads/*",
            "+refs/tags/*:refs/tags/*",
        ])
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|error| GitError::invalid(format!("could not run git fetch: {error}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        let message = if message.len() > 500 {
            &message[..message.floor_char_boundary(500)]
        } else {
            message
        };

        return Err(GitError::invalid(format!("git fetch failed: {message}")));
    }

    let after = ref_map(target)?;
    let mut report = MirrorReport::default();
    for (name, oid) in &after {
        if before.get(name) != Some(oid) {
            report.refs_updated += 1;
        }
    }
    for name in before.keys() {
        if !after.contains_key(name) {
            report.refs_deleted += 1;
        }
    }

    let current_head = target
        .head()
        .ok()
        .and_then(|head| head.referent_name().map(|name| name.as_bstr().to_string()));
    let wanted = default_branch
        .clone()
        .filter(|branch| after.contains_key(&format!("refs/heads/{branch}")));
    if let Some(branch) = &wanted {
        if current_head.as_deref() != Some(format!("refs/heads/{branch}").as_str()) {
            engine::set_head(target, branch)?;
        }
        report.default_branch = Some(branch.clone());
    } else if let Some(first) = after.keys().find(|name| name.starts_with("refs/heads/")) {
        let branch = first.trim_start_matches("refs/heads/");
        if current_head.as_deref() != Some(first.as_str()) {
            engine::set_head(target, branch)?;
        }
        report.default_branch = Some(branch.to_owned());
    }

    Ok(report)
}

/// Every branch and tag in `repo` as `full ref name -> object id`.
fn ref_map(repo: &gix::Repository) -> Result<BTreeMap<String, String>, GitError> {
    let mut refs = engine::branches(repo)?;
    refs.extend(engine::tags(repo)?);
    let map = refs
        .into_iter()
        .map(|reference| (reference.name, reference.target.to_string()))
        .collect();

    Ok(map)
}

/// The branch `HEAD` points at on the remote, read from `git ls-remote --symref <url> HEAD`.
/// `None` when the remote does not report one.
fn remote_default_branch(url: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["ls-remote", "--symref", url, "HEAD"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("ref: ") {
            let target = rest.split_whitespace().next()?;

            return target.strip_prefix("refs/heads/").map(str::to_owned);
        }
    }

    None
}

/// Copies loose object files and pack files that the target does not already have. Existing
/// target files with the same name are the same content-addressed (or pack-indexed) content and
/// are left untouched.
fn copy_objects(source: &Path, target: &Path) -> Result<usize, GitError> {
    let source_objects = source.join("objects");
    let target_objects = target.join("objects");
    let mut copied = 0;
    for entry in std::fs::read_dir(&source_objects)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy().to_string();
        if name == "info" {
            continue;
        }
        if name == "pack" {
            let destination = target_objects.join("pack");
            std::fs::create_dir_all(&destination)?;
            for file in std::fs::read_dir(entry.path())? {
                let file = file?;
                if !file.file_type()?.is_file() {
                    continue;
                }
                let destination = destination.join(file.file_name());
                if !destination.exists() {
                    std::fs::copy(file.path(), destination)?;
                    copied += 1;
                }
            }
            continue;
        }
        if name.len() != 2 || !entry.file_type()?.is_dir() {
            continue;
        }
        let destination = target_objects.join(&name);
        std::fs::create_dir_all(&destination)?;
        for file in std::fs::read_dir(entry.path())? {
            let file = file?;
            let destination = destination.join(file.file_name());
            if !destination.exists() {
                std::fs::copy(file.path(), destination)?;
                copied += 1;
            }
        }
    }

    Ok(copied)
}
