use std::sync::Arc;
use std::time::Duration;

use laravel::model::create;
use laravel::testing::prelude::*;
use russh::keys::{Algorithm, PrivateKey, PrivateKeyWithHashAlg, PublicKeyOrCertificate};

use app::git::{engine, storage};
use app::models::{Repository, RepositoryDeployKey, SshKey, User, Visibility};

struct Client;

impl russh::client::Handler for Client {
    type Error = russh::Error;

    async fn check_server_key(&mut self, _key: &PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

fn pkt(line: &str) -> Vec<u8> {
    let mut out = format!("{:04x}", line.len() + 4).into_bytes();
    out.extend_from_slice(line.as_bytes());
    out
}

fn signature() -> gix::actor::Signature {
    gix::actor::Signature {
        name: "Ada Lovelace".into(),
        email: "ada@example.com".into(),
        time: gix::date::Time {
            seconds: 1_700_000_000,
            offset: 0,
        },
    }
}

async fn bare_repository_with_commit(owner: &User, name: &str) -> laravel::Result<(Repository, gix::ObjectId)> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Private,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = repo.write_blob(b"hello over ssh\n")?.detach();
    let tree = repo
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: gix::bstr::BString::from("README.md"),
                oid: blob,
            }],
        })?
        .detach();
    let commit = repo
        .write_object(&gix::objs::Commit {
            tree,
            parents: Default::default(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: "ssh commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let full = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        full,
        gix::refs::Target::Object(commit),
        gix::refs::transaction::PreviousValue::MustNotExist,
        "first",
    ))?;

    Ok((repository, commit))
}

async fn connect_and_auth(
    addr: std::net::SocketAddr,
    key: PrivateKey,
) -> laravel::Result<Option<russh::client::Handle<Client>>> {
    let config = Arc::new(russh::client::Config::default());
    let mut session = russh::client::connect(config, addr, Client)
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let result = session
        .authenticate_publickey("git", PrivateKeyWithHashAlg::new(Arc::new(key), None))
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    if !result.success() {
        return Ok(None);
    }

    Ok(Some(session))
}

#[laravel::test]
async fn ssh_upload_pack_clones_for_registered_user_keys_and_deploy_keys(_app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (_repository, commit) = bare_repository_with_commit(&owner, "ssh-repo").await?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|error| laravel::Error::from(error))?;
    let addr = listener.local_addr().map_err(|error| laravel::Error::from(error))?;
    let host_key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    laravel::task::spawn(app::ssh::serve(listener, host_key));

    // A key that is not registered is rejected.
    let stranger = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    assert!(connect_and_auth(addr, stranger).await?.is_none());

    // A registered account key can fetch.
    let user_key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let public = user_key
        .public_key()
        .to_openssh()
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let parsed =
        SshKey::parse_public_key(&public).map_err(|message| laravel::Error::from(std::io::Error::other(message)))?;
    create!(SshKey {
        user: &owner,
        title: "laptop",
        fingerprint: parsed.fingerprint,
        public_key: public,
        last_used_at: None,
    })
    .await?;

    let session = connect_and_auth(addr, user_key)
        .await?
        .expect("the registered key authenticates");
    let mut channel = session
        .channel_open_session()
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    channel
        .exec(true, format!("git-upload-pack '{}/ssh-repo.git'", owner.username))
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let mut advertisement = Vec::new();
    loop {
        let message = tokio::time::timeout(Duration::from_secs(5), channel.wait())
            .await
            .map_err(|_| laravel::Error::from(std::io::Error::other("timed out waiting for advertisement")))?;
        match message {
            Some(russh::ChannelMsg::Data { data }) => {
                advertisement.extend_from_slice(&data);
                if advertisement.windows(4).any(|window| window == b"0000") {
                    break;
                }
            }
            Some(russh::ChannelMsg::Success) => continue,
            _ => break,
        }
    }
    let advertisement = String::from_utf8_lossy(&advertisement).to_string();
    assert!(
        advertisement.contains("refs/heads/main"),
        "advertisement: {advertisement:?}"
    );
    assert!(advertisement.contains("side-band-64k"));

    let mut request = Vec::new();
    request.extend(pkt(&format!("want {commit} side-band-64k ofs-delta\n")));
    request.extend_from_slice(b"0000");
    request.extend(pkt("done\n"));
    channel
        .data_bytes(request)
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let mut response = Vec::new();
    let mut exit_code = None;
    loop {
        let message = tokio::time::timeout(Duration::from_secs(5), channel.wait())
            .await
            .map_err(|_| laravel::Error::from(std::io::Error::other("timed out waiting for the pack")))?;
        match message {
            Some(russh::ChannelMsg::Data { data }) => response.extend_from_slice(&data),
            Some(russh::ChannelMsg::ExitStatus { exit_status }) => exit_code = Some(exit_status),
            Some(russh::ChannelMsg::Close) | None => break,
            _ => {}
        }
    }
    let response = String::from_utf8_lossy(&response).to_string();
    assert!(
        response.contains("NAK") || response.contains("ACK"),
        "response: {response:?}"
    );
    assert!(response.contains("PACK"), "response carries a packfile: {response:?}");
    assert_eq!(exit_code, Some(0));

    // A deploy key authenticates and may fetch only its repository.
    let other = bare_repository_with_commit(&owner, "other-repo").await?;
    let deploy_key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let deploy_public = deploy_key
        .public_key()
        .to_openssh()
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let deploy_parsed = SshKey::parse_public_key(&deploy_public)
        .map_err(|message| laravel::Error::from(std::io::Error::other(message)))?;
    let repository = Repository::first_where(Repository::owner_id.eq(owner.id) & Repository::name.eq("ssh-repo"))
        .await?
        .expect("repository");
    create!(RepositoryDeployKey {
        repository: &repository,
        title: "ci",
        fingerprint: deploy_parsed.fingerprint,
        public_key: deploy_public,
        can_write: false,
        created_by_id: Some(owner.id),
        last_used_at: None,
    })
    .await?;
    let _ = other;

    let deploy_session = connect_and_auth(addr, deploy_key)
        .await?
        .expect("the deploy key authenticates");
    let mut deploy_channel = deploy_session
        .channel_open_session()
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    deploy_channel
        .exec(true, format!("git-upload-pack '{}/other-repo.git'", owner.username))
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error.to_string())))?;
    let mut failed = false;
    loop {
        match tokio::time::timeout(Duration::from_secs(2), deploy_channel.wait()).await {
            Ok(Some(russh::ChannelMsg::Failure)) => {
                failed = true;
                break;
            }
            Ok(Some(russh::ChannelMsg::Data { .. })) => {}
            Ok(Some(russh::ChannelMsg::Close)) | Ok(None) => break,
            _ => break,
        }
    }
    assert!(
        failed,
        "the deploy key must not fetch a repository it is not attached to"
    );

    Ok(())
}
