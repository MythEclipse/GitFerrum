//! SSH Git transport: a russh server that authenticates registered account SSH keys and
//! repository deploy keys, serves `git-upload-pack` (clone/fetch) and `git-receive-pack` (push)
//! over the session channel with the same permission, branch-protection, hook and quota rules as
//! the HTTP transport.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use laravel::context::Context;
use laravel::model::update;
use russh::keys::HashAlg;
use russh::server::{
    Auth, ChannelOpenHandle, Config, Handler, Msg, Server as _, Session as ServerSession, VerifiedPublicKey,
};
use russh::{Channel, ChannelId, Preferred};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

use crate::git::transport::receive_pack::{self, BranchRule, PushPolicy};
use crate::git::transport::{pktline, upload_pack};
use crate::git::{engine, storage};
use crate::models::{BranchProtection, Repository, RepositoryDeployKey, RepositoryRole, SshKey, User};

#[derive(Clone, Debug)]
enum Identity {
    User(u64),
    DeployKey {
        repository_id: u64,
        can_write: bool,
        created_by_id: Option<u64>,
    },
}

struct UploadState {
    path: std::path::PathBuf,
    buffer: Vec<u8>,
    wants: Vec<String>,
    haves: Vec<String>,
    saw_have: bool,
}

struct ReceiveState {
    repository_id: u64,
    path: std::path::PathBuf,
    buffer: Vec<u8>,
    header: Option<(usize, bool)>,
}

enum Transfer {
    Upload(UploadState),
    Receive(ReceiveState),
}

#[derive(Clone, Default)]
pub struct SshHandler {
    context: Option<Context>,
    identity: Option<Identity>,
    transfers: Arc<Mutex<HashMap<ChannelId, Transfer>>>,
}

/// The russh server factory: every accepted connection gets its own handler carrying the
/// application context so database lookups work from russh's own tasks.
pub struct GitSshServer {
    context: Option<Context>,
}

impl russh::server::Server for GitSshServer {
    type Handler = SshHandler;

    fn new_client(&mut self, _peer: Option<std::net::SocketAddr>) -> SshHandler {
        SshHandler {
            context: self.context.clone(),
            ..SshHandler::default()
        }
    }
}

/// Serves SSH Git connections on `listener` until the listener fails.
pub async fn serve(listener: TcpListener, host_key: russh::keys::PrivateKey) -> Result<(), std::io::Error> {
    let mut config = Config::default();
    config.inactivity_timeout = Some(Duration::from_secs(300));
    config.auth_rejection_time = Duration::from_secs(1);
    config.auth_rejection_time_initial = Some(Duration::from_secs(0));
    config.keys = vec![host_key];
    config.preferred = Preferred::default();
    let config = Arc::new(config);
    let mut server = GitSshServer {
        context: Context::current(),
    };
    server.run_on_socket(config, &listener).await
}

enum Packet {
    Data(Vec<u8>),
    Flush,
}

fn drain_packets(buffer: &mut Vec<u8>) -> Vec<Packet> {
    let mut packets = Vec::new();
    loop {
        if buffer.len() < 4 {
            break;
        }
        let Ok(length) = usize::from_str_radix(&String::from_utf8_lossy(&buffer[..4]), 16) else {
            buffer.clear();
            break;
        };
        if length == 0 {
            buffer.drain(..4);
            packets.push(Packet::Flush);
            continue;
        }
        if length < 4 {
            buffer.drain(..4);
            continue;
        }
        if buffer.len() < length {
            break;
        }
        let payload = buffer[4..length].to_vec();
        buffer.drain(..length);
        packets.push(Packet::Data(payload));
    }

    packets
}

fn parse_command(command: &str) -> Option<(String, String, String)> {
    let command = command.trim();
    let (verb, rest) = command.split_once(' ')?;
    let verb = verb.trim().to_owned();
    if verb != "git-upload-pack" && verb != "git-receive-pack" {
        return None;
    }
    let path = rest.trim().trim_matches('\'').trim_matches('"');
    let path = path.trim_start_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, repository) = path.split_once('/')?;
    if owner.is_empty() || repository.is_empty() || repository.contains('/') {
        return None;
    }

    Some((verb, owner.to_owned(), repository.to_owned()))
}

async fn authorize_read(identity: &Identity, repository: &Repository) -> bool {
    match identity {
        Identity::User(user_id) => {
            let Some(user) = User::first_where(User::id.eq(*user_id)).await.ok().flatten() else {
                return false;
            };
            if user.is_suspended() || user.is_deleted() {
                return false;
            }
            repository.can_read(Some(&user)).await.unwrap_or(false)
        }
        Identity::DeployKey { repository_id, .. } => *repository_id == repository.id,
    }
}

async fn authorize_write(identity: &Identity, repository: &Repository) -> bool {
    if repository.is_archived() {
        return false;
    }
    match identity {
        Identity::User(user_id) => {
            let Some(user) = User::first_where(User::id.eq(*user_id)).await.ok().flatten() else {
                return false;
            };
            if user.is_suspended() || user.is_deleted() {
                return false;
            }
            repository.can_write(Some(&user)).await.unwrap_or(false)
        }
        Identity::DeployKey {
            repository_id,
            can_write,
            ..
        } => *repository_id == repository.id && *can_write,
    }
}

fn last_common_have(path: &std::path::Path, haves: &[String]) -> Option<String> {
    let repo = gix::open(path).ok()?;
    for line in haves.iter().rev() {
        let Some(hex) = line.trim_start().strip_prefix("have ") else {
            continue;
        };
        let hex = hex.trim();
        if let Ok(id) = gix::ObjectId::from_hex(hex.as_bytes())
            && repo.find_object(id).is_ok()
        {
            return Some(hex.to_owned());
        }
    }

    None
}

fn acknowledgement(common: Option<String>) -> Vec<u8> {
    match common {
        Some(id) => pktline::line_str(&format!("ACK {id}\n")),
        None => pktline::line_str("NAK\n"),
    }
}

/// Returns the byte offset of the packfile in a receive-pack request and whether a packfile is
/// expected at all (a push that only deletes refs sends no pack), once the command list's flush
/// packet has arrived.
fn receive_header(buffer: &[u8]) -> Option<(usize, bool)> {
    let mut position = 0usize;
    let mut needs_pack = false;
    let mut first = true;
    loop {
        if position + 4 > buffer.len() {
            return None;
        }
        let Ok(length) = usize::from_str_radix(&String::from_utf8_lossy(&buffer[position..position + 4]), 16) else {
            return Some((position + 4, true));
        };
        if length == 0 {
            return Some((position + 4, needs_pack));
        }
        if length < 4 || position + length > buffer.len() {
            return None;
        }
        let payload = &buffer[position + 4..position + length];
        position += length;
        let mut line = payload;
        if first {
            if let Some(nul) = line.iter().position(|byte| *byte == 0) {
                line = &line[..nul];
            }
            first = false;
        }
        let text = String::from_utf8_lossy(line).to_string();
        let mut parts = text.splitn(3, ' ');
        let _old = parts.next();
        let new = parts.next().unwrap_or_default();
        if new.chars().any(|character| character != '0') {
            needs_pack = true;
        }
    }
}

/// Finds how many bytes the packfile starting at `buffer[0]` occupies, or `None` while it is still
/// incomplete. Decompresses each entry into a sink to learn the length of its zlib stream.
fn pack_length(buffer: &[u8]) -> Option<usize> {
    if buffer.len() < 12 {
        return None;
    }
    if &buffer[..4] != b"PACK" {
        return Some(buffer.len());
    }
    let count = u32::from_be_bytes(buffer[8..12].try_into().ok()?) as usize;
    let mut position = 12usize;
    for _ in 0..count {
        let mut byte = *buffer.get(position)?;
        position += 1;
        let kind = (byte >> 4) & 7;
        while byte & 0x80 != 0 {
            byte = *buffer.get(position)?;
            position += 1;
        }
        match kind {
            1..=4 => {}
            6 => loop {
                let byte = *buffer.get(position)?;
                position += 1;
                if byte & 0x80 == 0 {
                    break;
                }
            },
            7 => {
                if position + 20 > buffer.len() {
                    return None;
                }
                position += 20;
            }
            _ => return Some(buffer.len()),
        }
        if position >= buffer.len() {
            return None;
        }
        let mut decoder = flate2::bufread::ZlibDecoder::new(&buffer[position..]);
        if std::io::copy(&mut decoder, &mut std::io::sink()).is_err() {
            return None;
        }
        let consumed = decoder.total_in() as usize;
        if consumed == 0 {
            return None;
        }
        position += consumed;
        if position > buffer.len() {
            return None;
        }
    }
    if buffer.len() < position + 20 {
        None
    } else {
        Some(position + 20)
    }
}

async fn push_policy(context: &Context, identity: &Identity, repository: &Repository) -> Option<(User, PushPolicy)> {
    let user = match identity {
        Identity::User(user_id) => User::first_where(User::id.eq(*user_id)).await.ok().flatten()?,
        Identity::DeployKey { created_by_id, .. } => {
            if let Some(created_by_id) = created_by_id {
                User::first_where(User::id.eq(*created_by_id)).await.ok().flatten()?
            } else {
                User::first_where(User::id.eq(repository.owner_id))
                    .await
                    .ok()
                    .flatten()?
            }
        }
    };
    let admin = match identity {
        Identity::User(_) => repository
            .role_for(Some(&user))
            .await
            .ok()
            .flatten()
            .is_some_and(|role| role >= RepositoryRole::Admin),
        Identity::DeployKey { .. } => false,
    };
    let rules = BranchProtection::query()
        .filter(BranchProtection::repository_id.eq(repository.id))
        .get()
        .await
        .ok()?
        .into_iter()
        .map(|protection| BranchRule {
            pattern: protection.pattern,
            restrict_pushes: protection.restrict_pushes,
            allow_deletions: protection.allow_deletions,
        })
        .collect();
    let _ = context;

    Some((user, PushPolicy { admin, rules }))
}

async fn process_receive(
    context: Context,
    repository_id: u64,
    path: std::path::PathBuf,
    identity: Identity,
    body: Vec<u8>,
) -> Result<Vec<u8>, String> {
    let context_copy = context.clone();
    context
        .scope(async move {
            let Some(mut repository) = Repository::first_where(Repository::id.eq(repository_id))
                .await
                .ok()
                .flatten()
            else {
                return Err("repository not found".to_owned());
            };
            if !authorize_write(&identity, &repository).await {
                return Err("write access is required".to_owned());
            }
            let (user, policy) = push_policy(&context_copy, &identity, &repository)
                .await
                .ok_or_else(|| "could not resolve the pusher".to_owned())?;

            let quota_mb = crate::settings::get_int(crate::settings::MAX_REPOSITORY_STORAGE_MB, 0)
                .await
                .map_err(|error| error.to_string())?;
            if let Some(limit) = crate::quotas::limit_bytes(quota_mb) {
                let (owner_id, repository_id) = (repository.owner_id, repository.id);
                let used = crate::git::blocking(move || {
                    let root = storage::root();
                    let path = storage::repository_path(&root, owner_id, repository_id);

                    Ok(crate::quotas::directory_usage(&path).0)
                })
                .await
                .map_err(|error| error.to_string())?;
                if used >= limit {
                    return Err("repository storage quota exceeded".to_owned());
                }
            }

            let (owner_id, repository_id) = (repository.owner_id, repository.id);
            let log_message = format!("push by {}", user.username);
            let path_for_push = path.clone();
            let push = crate::git::blocking(move || {
                let _lock = storage::RepositoryLock::acquire(
                    &storage::root(),
                    owner_id,
                    repository_id,
                    Duration::from_secs(10),
                )?;

                receive_pack::handle(&path_for_push, &body, &log_message, &policy)
            })
            .await
            .map_err(|error| error.to_string())?;
            if !push.updated.is_empty() {
                let now: laravel::time::Timestamp = laravel::now().into();
                update!(repository { pushed_at: now })
                    .await
                    .map_err(|error| error.to_string())?;
                crate::webhooks::dispatch(&repository, &user, "push", serde_json::json!({ "refs": push.updated }))
                    .await
                    .map_err(|error| error.to_string())?;
                crate::http::handlers::workflows::dispatch_push(&repository, &user, &push.updated)
                    .await
                    .map_err(|error| error.to_string())?;
            }

            Ok(push.report)
        })
        .await
}

impl Handler for SshHandler {
    type Error = russh::Error;

    async fn auth_publickey(&mut self, _user: &str, key: VerifiedPublicKey<'_>) -> Result<Auth, Self::Error> {
        let Some(context) = self.context.clone() else {
            return Ok(Auth::reject());
        };
        let fingerprint = key.public_key.fingerprint(HashAlg::Sha256).to_string();
        let identity = context
            .scope(async move {
                if let Ok(Some(mut ssh_key)) = SshKey::first_where(SshKey::fingerprint.eq(&fingerprint)).await {
                    let Ok(Some(user)) = User::first_where(User::id.eq(ssh_key.user_id)).await else {
                        return None;
                    };
                    if user.is_suspended() || user.is_deleted() {
                        return None;
                    }
                    let now: laravel::time::Timestamp = laravel::now().into();
                    let _ = update!(ssh_key {
                        last_used_at: Some(now)
                    })
                    .await;

                    return Some(Identity::User(user.id));
                }
                if let Ok(Some(deploy_key)) =
                    RepositoryDeployKey::first_where(RepositoryDeployKey::fingerprint.eq(&fingerprint)).await
                {
                    return Some(Identity::DeployKey {
                        repository_id: deploy_key.repository_id,
                        can_write: deploy_key.can_write,
                        created_by_id: deploy_key.created_by_id,
                    });
                }

                None
            })
            .await;
        match identity {
            Some(identity) => {
                self.identity = Some(identity);

                Ok(Auth::Accept)
            }
            None => Ok(Auth::reject()),
        }
    }

    async fn channel_open_session(
        &mut self,
        _channel: Channel<Msg>,
        reply: ChannelOpenHandle,
        _session: &mut ServerSession,
    ) -> Result<(), Self::Error> {
        reply.accept().await;

        Ok(())
    }

    async fn exec_request(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        session: &mut ServerSession,
    ) -> Result<(), Self::Error> {
        let command = String::from_utf8_lossy(data).to_string();
        let handle = session.handle();
        let Some(identity) = self.identity.clone() else {
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        };
        let Some(context) = self.context.clone() else {
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        };
        let Some((verb, owner, name)) = parse_command(&command) else {
            let _ = handle
                .extended_data(
                    channel,
                    1,
                    "GitFerrum: only git-upload-pack and git-receive-pack are supported.\n",
                )
                .await;
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        };
        let receive = verb == "git-receive-pack";
        let resolved = context
            .clone()
            .scope(async move {
                let (repository, _owner) = Repository::lookup(&owner, &name).await.ok().flatten()?;
                if receive {
                    if !authorize_write(&identity, &repository).await {
                        return None;
                    }
                } else if !authorize_read(&identity, &repository).await {
                    return None;
                }

                Some(repository)
            })
            .await;
        let Some(repository) = resolved else {
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        };
        let root = context.clone().scope(async { storage::root() }).await;
        let (owner_id, repository_id) = (repository.owner_id, repository.id);
        let path = storage::repository_path(&root, owner_id, repository_id);
        let root_for_open = root.clone();
        let advertisement = match context
            .clone()
            .scope(async move {
                crate::git::blocking(move || {
                    let repo = engine::open(&root_for_open, owner_id, repository_id)?;
                    if receive {
                        receive_pack::advertise_refs(&repo)
                    } else {
                        upload_pack::advertise_v1_refs(&repo)
                    }
                })
                .await
            })
            .await
        {
            Ok(advertisement) => advertisement,
            Err(_) => {
                let _ = handle.channel_failure(channel).await;

                return Ok(());
            }
        };
        let _ = handle.channel_success(channel).await;
        let _ = handle.data(channel, advertisement).await;
        let transfer = if receive {
            Transfer::Receive(ReceiveState {
                repository_id,
                path,
                buffer: Vec::new(),
                header: None,
            })
        } else {
            Transfer::Upload(UploadState {
                path,
                buffer: Vec::new(),
                wants: Vec::new(),
                haves: Vec::new(),
                saw_have: false,
            })
        };
        self.transfers.lock().await.insert(channel, transfer);

        Ok(())
    }

    async fn data(&mut self, channel: ChannelId, data: &[u8], session: &mut ServerSession) -> Result<(), Self::Error> {
        let handle = session.handle();
        let mut transfers = self.transfers.lock().await;
        let Some(transfer) = transfers.get_mut(&channel) else {
            return Ok(());
        };
        match transfer {
            Transfer::Upload(state) => {
                state.buffer.extend_from_slice(data);
                let packets = drain_packets(&mut state.buffer);
                let mut reply = Vec::new();
                let mut done = false;
                for packet in packets {
                    match packet {
                        Packet::Flush => {
                            if state.saw_have && !done {
                                let common = last_common_have(&state.path, &state.haves);
                                reply.extend(acknowledgement(common));
                                state.saw_have = false;
                            }
                        }
                        Packet::Data(payload) => {
                            let text = String::from_utf8_lossy(&payload).to_string();
                            if text.starts_with("want ") {
                                state.wants.push(text);
                            } else if text.starts_with("have ") {
                                state.haves.push(text);
                                state.saw_have = true;
                            } else if text.trim() == "done" {
                                done = true;
                            }
                        }
                    }
                }
                if done {
                    let mut body = Vec::new();
                    for line in &state.wants {
                        body.extend(pktline::line_str(line));
                    }
                    body.extend(pktline::flush());
                    for line in &state.haves {
                        body.extend(pktline::line_str(line));
                    }
                    body.extend(pktline::line_str("done\n"));
                    let path = state.path.clone();
                    let context = self.context.clone();
                    let response = match context {
                        Some(context) => context
                            .scope(async move {
                                crate::git::blocking(move || {
                                    let repo = gix::open(&path)?;

                                    upload_pack::handle_any(&repo, &body)
                                })
                                .await
                            })
                            .await
                            .unwrap_or_default(),
                        None => Vec::new(),
                    };
                    reply.extend(response);
                    transfers.remove(&channel);
                }
                drop(transfers);
                if !reply.is_empty() {
                    let _ = handle.data(channel, reply).await;
                }
                if done {
                    let _ = handle.exit_status_request(channel, 0).await;
                    let _ = handle.eof(channel).await;
                    let _ = handle.close(channel).await;
                }
            }
            Transfer::Receive(state) => {
                state.buffer.extend_from_slice(data);
                if state.header.is_none() {
                    state.header = receive_header(&state.buffer);
                }
                let Some((pack_start, needs_pack)) = state.header else {
                    return Ok(());
                };
                let body = if needs_pack {
                    match pack_length(&state.buffer[pack_start..]) {
                        Some(length) => state.buffer[..pack_start + length].to_vec(),
                        None => return Ok(()),
                    }
                } else {
                    state.buffer[..pack_start].to_vec()
                };
                let Transfer::Receive(state) = transfers.remove(&channel).expect("transfer exists") else {
                    return Ok(());
                };
                drop(transfers);
                let Some(context) = self.context.clone() else {
                    return Ok(());
                };
                let Some(identity) = self.identity.clone() else {
                    return Ok(());
                };
                let outcome = process_receive(context, state.repository_id, state.path, identity, body).await;
                match outcome {
                    Ok(report) => {
                        if !report.is_empty() {
                            let _ = handle.data(channel, report).await;
                        }
                        let _ = handle.exit_status_request(channel, 0).await;
                    }
                    Err(message) => {
                        let _ = handle
                            .extended_data(channel, 1, format!("GitFerrum: {message}\n"))
                            .await;
                        let _ = handle.exit_status_request(channel, 1).await;
                    }
                }
                let _ = handle.eof(channel).await;
                let _ = handle.close(channel).await;
            }
        }

        Ok(())
    }
}
