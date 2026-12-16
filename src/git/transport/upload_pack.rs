use gix::hash::ObjectId;

use crate::git::engine;
use crate::git::error::GitError;
use crate::git::transport::pack;
use crate::git::transport::pktline::{self, Packet, Reader};

pub const AGENT: &str = concat!("gitferrum/", env!("CARGO_PKG_VERSION"));

/// Whether the client asked for wire protocol v2 through the `Git-Protocol` HTTP header.
pub fn wants_v2(header: Option<&str>) -> bool {
    header.is_some_and(|value| value.split(':').any(|part| part.trim() == "version=2"))
}

/// The protocol v2 capability advertisement served for `GET info/refs?service=git-upload-pack`.
pub fn advertise() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(pktline::line_str("# service=git-upload-pack\n"));
    out.extend(pktline::flush());
    out.extend(pktline::line_str("version 2\n"));
    out.extend(pktline::line_str(&format!("agent={AGENT}\n")));
    out.extend(pktline::line_str("ls-refs=unborn\n"));
    out.extend(pktline::line_str("fetch=wait-for-done\n"));
    out.extend(pktline::line_str("object-format=sha1\n"));
    out.extend(pktline::flush());

    out
}

/// The protocol v0/v1 reference advertisement (used when the client did not request v2).
pub fn advertise_v1(repo: &gix::Repository) -> Result<Vec<u8>, GitError> {
    let mut out = Vec::new();
    out.extend(pktline::line_str("# service=git-upload-pack\n"));
    out.extend(pktline::flush());
    out.extend(advertise_v1_refs(repo)?);

    Ok(out)
}

/// The protocol v0/v1 reference list without the HTTP `# service=` header: the SSH transport
/// sends exactly this after the client runs `git-upload-pack`.
pub fn advertise_v1_refs(repo: &gix::Repository) -> Result<Vec<u8>, GitError> {
    let mut capabilities = format!("thin-pack side-band-64k ofs-delta agent={AGENT} object-format=sha1");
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
            super::receive_pack::ZERO_ID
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

/// Whether the first pkt-line of a POST body is a protocol v2 command.
pub fn is_v2_request(body: &[u8]) -> bool {
    match Reader::new(body).next() {
        Ok(Some(Packet::Data(payload))) => payload.starts_with(b"command="),
        _ => false,
    }
}

/// Answers either a protocol v2 request (`ls-refs`/`fetch`) or a protocol v0/v1 upload-pack
/// request (want/have negotiation).
pub fn handle_any(repo: &gix::Repository, body: &[u8]) -> Result<Vec<u8>, GitError> {
    if is_v2_request(body) {
        handle(repo, body)
    } else {
        handle_v1(repo, body)
    }
}

fn handle_v1(repo: &gix::Repository, body: &[u8]) -> Result<Vec<u8>, GitError> {
    let mut reader = Reader::new(body);
    let mut wants: Vec<ObjectId> = Vec::new();
    let mut haves: Vec<ObjectId> = Vec::new();
    let mut capabilities = String::new();
    let mut done = false;
    while let Some(packet) = reader.next()? {
        let Packet::Data(payload) = packet else {
            continue;
        };
        let text = pktline::text(payload)?;
        if let Some(rest) = text.strip_prefix("want ") {
            let mut parts = rest.split_whitespace();
            let id = parse_id(parts.next().unwrap_or_default())?;
            wants.push(id);
            if capabilities.is_empty() {
                capabilities = parts.collect::<Vec<_>>().join(" ");
            }
        } else if let Some(rest) = text.strip_prefix("have ") {
            haves.push(parse_id(rest.trim())?);
        } else if text.trim() == "done" {
            done = true;
        }
    }
    if wants.is_empty() {
        return Err(GitError::protocol("upload-pack: no want lines"));
    }
    for want in &wants {
        if repo.try_find_object(*want)?.is_none() {
            return Err(GitError::protocol(format!("upload-pack: not our ref {want}")));
        }
    }
    let common: Vec<ObjectId> = haves
        .into_iter()
        .filter(|id| repo.try_find_object(*id).ok().flatten().is_some())
        .collect();

    let mut out = Vec::new();
    if let Some(last) = common.last() {
        out.extend(pktline::line_str(&format!("ACK {last}\n")));
    } else {
        out.extend(pktline::line_str("NAK\n"));
    }
    if !done {
        return Ok(out);
    }
    let objects = pack::objects_to_send(repo, &wants, &common, true)?;
    let pack = pack::build_pack(repo, objects)?;
    if capabilities
        .split_whitespace()
        .any(|capability| capability == "side-band-64k")
    {
        pktline::sideband(&mut out, 1, &pack);
        out.extend(pktline::flush());
    } else {
        out.extend_from_slice(&pack);
    }

    Ok(out)
}

/// Answers a protocol v2 `POST git-upload-pack` request: either `ls-refs` or `fetch`.
pub fn handle(repo: &gix::Repository, body: &[u8]) -> Result<Vec<u8>, GitError> {
    let request = Request::parse(body)?;

    match request.command.as_str() {
        "ls-refs" => ls_refs(repo, &request.args),
        "fetch" => fetch(repo, &request.args),
        other => Err(GitError::protocol(format!("unknown command `{other}`"))),
    }
}

struct Request {
    command: String,
    args: Vec<String>,
}

impl Request {
    fn parse(body: &[u8]) -> Result<Self, GitError> {
        let mut reader = Reader::new(body);
        let mut command = None;
        let mut args = Vec::new();

        loop {
            match reader.next()? {
                Some(Packet::Data(payload)) => {
                    let line = pktline::text(payload)?;
                    if let Some(name) = line.strip_prefix("command=") {
                        command = Some(name.to_owned());
                    }
                }
                Some(Packet::Delim) => break,
                Some(Packet::Flush) | None => {
                    return Err(GitError::protocol("the request has no command"));
                }
                Some(Packet::ResponseEnd) => {
                    return Err(GitError::protocol("unexpected response-end packet"));
                }
            }
        }

        loop {
            match reader.next()? {
                Some(Packet::Data(payload)) => args.push(pktline::text(payload)?.to_owned()),
                Some(Packet::Flush) | None => break,
                _ => return Err(GitError::protocol("malformed request arguments")),
            }
        }

        Ok(Self {
            command: command.ok_or_else(|| GitError::protocol("the request has no command"))?,
            args,
        })
    }
}

fn ls_refs(repo: &gix::Repository, args: &[String]) -> Result<Vec<u8>, GitError> {
    let symrefs = args.iter().any(|arg| arg == "symrefs");
    let peel = args.iter().any(|arg| arg == "peel");
    let unborn = args.iter().any(|arg| arg == "unborn");
    let prefixes: Vec<&str> = args.iter().filter_map(|arg| arg.strip_prefix("ref-prefix ")).collect();
    let matches = |name: &str| prefixes.is_empty() || prefixes.iter().any(|prefix| name.starts_with(prefix));

    let mut out = Vec::new();
    let head = repo.head()?;
    let head_target = head.referent_name().map(|name| name.as_bstr().to_string());

    if matches("HEAD") {
        if let Some(id) = head.id() {
            let mut line = format!("{} HEAD", pktline::hex_id(&id));
            if symrefs && let Some(target) = &head_target {
                line.push_str(&format!(" symref-target:{target}"));
            }
            line.push('\n');
            out.extend(pktline::line_str(&line));
        } else if unborn && let Some(target) = &head_target {
            out.extend(pktline::line_str(&format!("unborn HEAD symref-target:{target}\n")));
        }
    }

    for reference in engine::branches(repo)? {
        if matches(&reference.name) {
            out.extend(pktline::line_str(&format!("{} {}\n", reference.target, reference.name)));
        }
    }

    for reference in engine::tags(repo)? {
        if !matches(&reference.name) {
            continue;
        }
        let mut line = format!("{} {}", reference.target, reference.name);
        if peel && let Some(peeled) = reference.peeled {
            line.push_str(&format!(" peeled:{peeled}"));
        }
        line.push('\n');
        out.extend(pktline::line_str(&line));
    }

    out.extend(pktline::flush());

    Ok(out)
}

#[derive(Default)]
struct FetchRequest {
    wants: Vec<ObjectId>,
    haves: Vec<ObjectId>,
    done: bool,
    include_tag: bool,
}

impl FetchRequest {
    fn parse(args: &[String]) -> Result<Self, GitError> {
        let mut request = Self::default();

        for arg in args {
            if let Some(id) = arg.strip_prefix("want ") {
                request.wants.push(parse_id(id)?);
            } else if let Some(id) = arg.strip_prefix("have ") {
                request.haves.push(parse_id(id)?);
            } else if arg == "done" {
                request.done = true;
            } else if arg == "include-tag" {
                request.include_tag = true;
            } else if matches!(
                arg.as_str(),
                "thin-pack" | "no-progress" | "ofs-delta" | "wait-for-done"
            ) {
                // Accepted capabilities that don't change what this server sends.
            } else {
                return Err(GitError::protocol(format!("unsupported fetch argument `{arg}`")));
            }
        }

        if request.wants.is_empty() && request.done {
            return Err(GitError::protocol("a fetch needs at least one want"));
        }

        Ok(request)
    }
}

fn fetch(repo: &gix::Repository, args: &[String]) -> Result<Vec<u8>, GitError> {
    let request = FetchRequest::parse(args)?;

    for want in &request.wants {
        if repo.try_find_object(*want)?.is_none() {
            return Err(GitError::protocol(format!("upload-pack: not our ref {want}")));
        }
    }

    let mut common = Vec::new();
    for have in &request.haves {
        if repo.try_find_object(*have)?.is_some() {
            common.push(*have);
        }
    }

    if !request.done {
        return Ok(acknowledgments(&common));
    }

    let objects = pack::objects_to_send(repo, &request.wants, &common, request.include_tag)?;
    let pack = pack::build_pack(repo, objects)?;

    let mut out = Vec::new();
    out.extend(pktline::line_str("packfile\n"));
    pktline::sideband(&mut out, 1, &pack);
    out.extend(pktline::flush());

    Ok(out)
}

/// The `acknowledgments` section of a fetch that hasn't ended with `done`. This server never
/// declares itself `ready`; the client keeps sending haves until it sends `done`.
fn acknowledgments(common: &[ObjectId]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(pktline::line_str("acknowledgments\n"));

    if common.is_empty() {
        out.extend(pktline::line_str("NAK\n"));
    } else {
        for id in common {
            out.extend(pktline::line_str(&format!("ACK {id}\n")));
        }
    }

    out.extend(pktline::flush());

    out
}

pub fn parse_id(hex: &str) -> Result<ObjectId, GitError> {
    ObjectId::from_hex(hex.as_bytes()).map_err(|_| GitError::protocol(format!("invalid object id `{hex}`")))
}
