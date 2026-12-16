use std::path::Path;
use std::sync::atomic::AtomicBool;

use gix::bstr::{BString, ByteSlice};
use gix::hash::ObjectId;
use gix::refs::FullName;
use gix::refs::Target;
use gix::refs::transaction::{PreviousValue, RefEdit};

use crate::git::engine;
use crate::git::error::GitError;
use crate::git::transport::pktline::{self, Packet, Reader};
use crate::git::transport::upload_pack::AGENT;

pub const ZERO_ID: &str = "0000000000000000000000000000000000000000";

/// The reference advertisement for `GET info/refs?service=git-receive-pack`. Push always speaks
/// protocol v0, so this is a v0 advertisement regardless of the client's `Git-Protocol` header.
pub fn advertise(repo: &gix::Repository) -> Result<Vec<u8>, GitError> {
    let mut out = Vec::new();
    out.extend(pktline::line_str("# service=git-receive-pack\n"));
    out.extend(pktline::flush());
    out.extend(advertise_refs(repo)?);

    Ok(out)
}

/// The receive-pack reference advertisement without the HTTP `# service=` header, as sent over
/// the SSH transport.
pub fn advertise_refs(repo: &gix::Repository) -> Result<Vec<u8>, GitError> {
    let mut capabilities =
        format!("report-status delete-refs side-band-64k quiet ofs-delta object-format=sha1 agent={AGENT}");
    if let Some(referent) = repo.head()?.referent_name() {
        capabilities.push_str(&format!(" symref=HEAD:{referent}"));
    }

    let mut refs = engine::branches(repo)?;
    refs.extend(engine::tags(repo)?);
    refs.sort_by(|a, b| a.name.cmp(&b.name));

    let mut out = Vec::new();
    if refs.is_empty() {
        out.extend(pktline::line_str(&format!(
            "{} capabilities^{{}}\0{capabilities}\n",
            ZERO_ID
        )));
    } else {
        for (index, reference) in refs.iter().enumerate() {
            let line = if index == 0 {
                format!("{} {}\0{capabilities}\n", reference.target, reference.name)
            } else {
                format!("{} {}\n", reference.target, reference.name)
            };
            out.extend(pktline::line_str(&line));
        }
    }
    out.extend(pktline::flush());

    Ok(out)
}

pub struct Push {
    /// The response body for `POST git-receive-pack`.
    pub report: Vec<u8>,
    /// Full names of the references that changed.
    pub updated: Vec<String>,
}

/// What a push may do to the repository's protected branches, built by the caller from the
/// branch protection rows and the pusher's role.
#[derive(Debug, Clone, Default)]
pub struct PushPolicy {
    /// The pusher administers the repository, so admin-only rules don't block them.
    pub admin: bool,
    pub rules: Vec<BranchRule>,
}

/// One protected-branch rule as the push path sees it.
#[derive(Debug, Clone)]
pub struct BranchRule {
    /// Glob over the branch name (`main`, `release/*`).
    pub pattern: String,
    /// Only administrators may push to matching branches.
    pub restrict_pushes: bool,
    /// Matching branches may be deleted.
    pub allow_deletions: bool,
}

impl PushPolicy {
    /// The reason a push to `name` is refused, if any.
    fn blocked(&self, name: &str, is_delete: bool) -> Option<String> {
        let branch = name.strip_prefix("refs/heads/")?;
        for rule in self
            .rules
            .iter()
            .filter(|rule| crate::support::glob::matches(&rule.pattern, branch))
        {
            if is_delete && !rule.allow_deletions {
                return Some("protected branch: deletion is not allowed".to_owned());
            }
            if rule.restrict_pushes && !self.admin {
                return Some("protected branch: only administrators can push".to_owned());
            }
        }

        None
    }
}

struct Command {
    old: ObjectId,
    new: ObjectId,
    name: String,
}

/// Processes a `POST git-receive-pack` body: validates the commands, indexes the sent pack,
/// enforces fast-forward updates on branches, then applies the reference updates.
pub fn handle(path: &Path, body: &[u8], log_message: &str, policy: &PushPolicy) -> Result<Push, GitError> {
    let repo = gix::open(path)?;
    let (commands, capabilities, pack_bytes) = parse_commands(body)?;
    let sideband = capabilities.iter().any(|capability| capability == "side-band-64k");
    let report_status = capabilities
        .iter()
        .any(|capability| capability == "report-status" || capability == "report-status-v2");

    let mut errors: Vec<Option<String>> = commands
        .iter()
        .map(|command| validate_ref_name(&command.name))
        .collect();

    let mut unpack_error = None;
    let mut keep_path = None;
    if !pack_bytes.is_empty() {
        match index_pack(&repo, pack_bytes) {
            Ok(outcome) => keep_path = outcome.keep_path,
            Err(error) => unpack_error = Some(error.to_string()),
        }
    }

    let repo = gix::open(path)?;
    let mut updated = Vec::new();
    for (index, command) in commands.iter().enumerate() {
        if errors[index].is_some() {
            continue;
        }
        if unpack_error.is_some() {
            errors[index] = Some("unpacker error".to_owned());
            continue;
        }
        match apply(&repo, command, log_message, policy) {
            Ok(()) => updated.push(command.name.clone()),
            Err(error) => errors[index] = Some(error),
        }
    }

    if let Some(keep_path) = keep_path {
        let _ = std::fs::remove_file(keep_path);
    }

    let report = if report_status {
        render_report(unpack_error.as_deref(), &commands, &errors, sideband)
    } else {
        Vec::new()
    };

    Ok(Push { report, updated })
}

#[allow(clippy::type_complexity)]
fn parse_commands(body: &[u8]) -> Result<(Vec<Command>, Vec<String>, &[u8]), GitError> {
    let mut reader = Reader::new(body);
    let mut commands = Vec::new();
    let mut capabilities = Vec::new();
    let mut first = true;

    loop {
        match reader.next()? {
            Some(Packet::Data(payload)) => {
                let mut command = payload;
                if first {
                    if let Some(position) = command.iter().position(|byte| *byte == 0) {
                        let (rest, declared) = command.split_at(position);
                        capabilities = pktline::text(&declared[1..])?
                            .split_whitespace()
                            .map(ToOwned::to_owned)
                            .collect();
                        command = rest;
                    }
                    first = false;
                }
                let line = pktline::text(command)?;
                let mut parts = line.splitn(3, ' ');
                let old = parts
                    .next()
                    .ok_or_else(|| GitError::protocol("receive-pack command has no old id"))?;
                let new = parts
                    .next()
                    .ok_or_else(|| GitError::protocol("receive-pack command has no new id"))?;
                let name = parts
                    .next()
                    .ok_or_else(|| GitError::protocol("receive-pack command has no ref name"))?;
                commands.push(Command {
                    old: crate::git::transport::upload_pack::parse_id(old)?,
                    new: crate::git::transport::upload_pack::parse_id(new)?,
                    name: name.to_owned(),
                });
            }
            Some(Packet::Flush) => break,
            Some(_) => return Err(GitError::protocol("malformed receive-pack command list")),
            None => return Err(GitError::protocol("the push has no commands")),
        }
    }

    if commands.is_empty() {
        return Err(GitError::protocol("the push has no commands"));
    }

    Ok((commands, capabilities, reader.remaining()))
}

/// Only branches and tags may be pushed, and each name must satisfy Git's reference naming rules.
fn validate_ref_name(name: &str) -> Option<String> {
    if !(name.starts_with("refs/heads/") || name.starts_with("refs/tags/")) {
        return Some("only branches and tags can be pushed".to_owned());
    }
    if gix::validate::reference::name(name.as_bytes().as_bstr()).is_err() {
        return Some("funny refname".to_owned());
    }

    None
}

fn index_pack(repo: &gix::Repository, pack: &[u8]) -> Result<gix_pack::bundle::write::Outcome, GitError> {
    let pack_dir = repo.git_dir().join("objects").join("pack");
    std::fs::create_dir_all(&pack_dir)?;

    let should_interrupt = AtomicBool::new(false);
    let mut progress = gix::progress::Discard;
    let outcome = gix_pack::Bundle::write_to_directory(
        &mut std::io::BufReader::new(pack),
        Some(&pack_dir),
        &mut progress,
        &should_interrupt,
        Some(repo.objects.clone()),
        repo.object_hash(),
        gix_pack::bundle::write::Options::default(),
    )?;

    Ok(outcome)
}

/// Applies one command to the repository, returning the reason it was rejected.
fn apply(repo: &gix::Repository, command: &Command, log_message: &str, policy: &PushPolicy) -> Result<(), String> {
    let current = repo
        .try_find_reference(command.name.as_str())
        .map_err(|error| error.to_string())?
        .and_then(|reference| reference.try_id())
        .map(|id| id.detach());

    let old_is_zero = command.old.is_null();
    if let Some(reason) = policy.blocked(&command.name, command.new.is_null()) {
        return Err(reason);
    }
    let matches = match (current, old_is_zero) {
        (None, true) => true,
        (Some(actual), false) => actual == command.old,
        _ => false,
    };
    if !matches {
        return Err("stale info".to_owned());
    }

    let name = FullName::try_from(command.name.as_str()).map_err(|_| "funny refname".to_owned())?;
    let log = BString::from(log_message);

    if command.new.is_null() {
        if old_is_zero {
            return Err("stale info".to_owned());
        }
        repo.edit_reference(RefEdit::delete(
            name,
            PreviousValue::MustExistAndMatch(Target::Object(command.old)),
        ))
        .map_err(|error| error.to_string())?;

        return Ok(());
    }

    if repo.find_object(command.new).is_err() {
        return Err("missing necessary objects".to_owned());
    }

    if command.name.starts_with("refs/heads/") {
        let kind = repo.find_object(command.new).map_err(|error| error.to_string())?.kind;
        if kind != gix::objs::Kind::Commit {
            return Err("a branch must point to a commit".to_owned());
        }
        if !old_is_zero
            && !repo
                .is_ancestor(command.old, command.new)
                .map_err(|error| error.to_string())?
        {
            return Err("non-fast-forward".to_owned());
        }
    }

    let expected = if old_is_zero {
        PreviousValue::MustNotExist
    } else {
        PreviousValue::MustExistAndMatch(Target::Object(command.old))
    };
    repo.edit_reference(RefEdit::update(name, Target::Object(command.new), expected, log))
        .map_err(|error| error.to_string())?;

    Ok(())
}

fn render_report(
    unpack_error: Option<&str>,
    commands: &[Command],
    errors: &[Option<String>],
    sideband: bool,
) -> Vec<u8> {
    let mut inner = Vec::new();
    match unpack_error {
        Some(message) => inner.extend(pktline::line_str(&format!("unpack {message}\n"))),
        None => inner.extend(pktline::line_str("unpack ok\n")),
    }
    for (command, error) in commands.iter().zip(errors) {
        match error {
            None => inner.extend(pktline::line_str(&format!("ok {}\n", command.name))),
            Some(reason) => inner.extend(pktline::line_str(&format!("ng {} {reason}\n", command.name))),
        }
    }
    inner.extend(pktline::flush());

    if sideband {
        let mut out = Vec::new();
        pktline::sideband(&mut out, 1, &inner);
        out.extend(pktline::flush());
        out
    } else {
        inner
    }
}
