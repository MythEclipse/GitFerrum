//! SSH Git transport: a russh server that authenticates registered account SSH keys and
//! repository deploy keys, then serves `git-upload-pack` over the channel (clone/fetch).
//! Push over SSH (`git-receive-pack`) is refused for now.

use std::collections::HashMap;
use std::sync::Arc;

use russh::keys::HashAlg;
use russh::server::{
    Auth, ChannelOpenHandle, Config, Handler, Msg, Server as _, Session as ServerSession, VerifiedPublicKey,
};
use russh::{Channel, ChannelId, Preferred};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

use crate::git::transport::{pktline, upload_pack};
use crate::git::{engine, storage};
use crate::models::{Repository, RepositoryDeployKey, SshKey, User};

#[derive(Clone, Debug)]
enum Identity {
    User(u64),
    DeployKey { repository_id: u64 },
}

#[derive(Clone)]
struct Transfer {
    path: std::path::PathBuf,
    buffer: Vec<u8>,
    wants: Vec<String>,
    haves: Vec<String>,
    saw_have: bool,
}

#[derive(Clone, Default)]
pub struct SshHandler {
    context: Option<laravel::context::Context>,
    identity: Option<Identity>,
    transfers: Arc<Mutex<HashMap<ChannelId, Transfer>>>,
}

/// Serves SSH Git connections on `listener` until the listener fails.
pub async fn serve(listener: TcpListener, host_key: russh::keys::PrivateKey) -> Result<(), std::io::Error> {
    let config = Arc::new(Config {
        inactivity_timeout: Some(std::time::Duration::from_secs(300)),
        auth_rejection_time: std::time::Duration::from_secs(1),
        auth_rejection_time_initial: Some(std::time::Duration::from_secs(0)),
        keys: vec![host_key],
        preferred: Preferred::default(),
        ..Config::default()
    });
    let mut server = GitSshServer {
        context: laravel::context::Context::current(),
    };
    server.run_on_socket(config, &listener).await
}

/// The russh server factory: every accepted connection gets its own handler carrying the
/// application context so database lookups work from russh's own tasks.
pub struct GitSshServer {
    context: Option<laravel::context::Context>,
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

async fn authorize(identity: &Identity, repository: &Repository) -> bool {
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
        Identity::DeployKey { repository_id } => *repository_id == repository.id,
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
                    let _ = laravel::model::update!(ssh_key {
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
        let Some((verb, owner, name)) = parse_command(&command) else {
            let _ = handle
                .extended_data(channel, 1, "GitFerrum: only git-upload-pack is supported.\n")
                .await;
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        };
        let Some(context) = self.context.clone() else {
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        };
        let resolved = context
            .clone()
            .scope(async move {
                let (repository, _owner) = Repository::lookup(&owner, &name).await.ok().flatten()?;
                if !authorize(&identity, &repository).await {
                    return None;
                }

                Some(repository)
            })
            .await;
        let Some(repository) = resolved else {
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        };
        if verb == "git-receive-pack" {
            let _ = handle
                .extended_data(channel, 1, "GitFerrum: push over SSH is not enabled yet; use HTTPS.\n")
                .await;
            let _ = handle.channel_failure(channel).await;

            return Ok(());
        }
        let root = context.clone().scope(async { storage::root() }).await;
        let (owner_id, repository_id) = (repository.owner_id, repository.id);
        let path = storage::repository_path(&root, owner_id, repository_id);
        let advertisement = match context
            .clone()
            .scope(async move {
                crate::git::blocking(move || {
                    let repo = engine::open(&root, owner_id, repository_id)?;

                    upload_pack::advertise_v1_refs(&repo)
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
        self.transfers.lock().await.insert(
            channel,
            Transfer {
                path,
                buffer: Vec::new(),
                wants: Vec::new(),
                haves: Vec::new(),
                saw_have: false,
            },
        );

        Ok(())
    }

    async fn data(&mut self, channel: ChannelId, data: &[u8], session: &mut ServerSession) -> Result<(), Self::Error> {
        let handle = session.handle();
        let mut transfers = self.transfers.lock().await;
        let Some(transfer) = transfers.get_mut(&channel) else {
            return Ok(());
        };
        transfer.buffer.extend_from_slice(data);
        let packets = drain_packets(&mut transfer.buffer);
        let mut reply = Vec::new();
        let mut done = false;
        for packet in packets {
            match packet {
                Packet::Flush => {
                    if transfer.saw_have && !done {
                        let common = last_common_have(&transfer.path, &transfer.haves);
                        reply.extend(acknowledgement(common));
                        transfer.saw_have = false;
                    }
                }
                Packet::Data(payload) => {
                    let text = String::from_utf8_lossy(&payload).to_string();
                    if text.starts_with("want ") {
                        transfer.wants.push(text);
                    } else if text.starts_with("have ") {
                        transfer.haves.push(text);
                        transfer.saw_have = true;
                    } else if text.trim() == "done" {
                        done = true;
                    }
                }
            }
        }
        if done {
            let mut body = Vec::new();
            for line in &transfer.wants {
                body.extend(pktline::line_str(line));
            }
            body.extend(pktline::flush());
            for line in &transfer.haves {
                body.extend(pktline::line_str(line));
            }
            body.extend(pktline::line_str("done\n"));
            let path = transfer.path.clone();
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

        Ok(())
    }
}
