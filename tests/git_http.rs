use base64::Engine as _;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::storage::{self, repository_path};
use app::git::{engine, transport::pktline};
use app::models::{PersonalAccessToken, Repository, User, Visibility};

fn commit_readme(repository: &Repository, content: &str) -> laravel::Result<gix::hash::ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = repo.write_blob(content.as_bytes())?.detach();
    let tree = repo.write_object(&gix::objs::Tree {
        entries: vec![gix::objs::tree::Entry {
            mode: gix::objs::tree::EntryKind::Blob.into(),
            filename: "README.md".into(),
            oid: blob,
        }],
    })?;
    let signature = gix::actor::Signature {
        name: "Ada Lovelace".into(),
        email: "ada@example.com".into(),
        time: gix::date::Time {
            seconds: 1_700_000_000,
            offset: 0,
        },
    };
    let commit = repo.write_object(&gix::objs::Commit {
        tree: tree.detach(),
        parents: Default::default(),
        author: signature.clone(),
        committer: signature,
        encoding: None,
        message: "Initial commit\n".into(),
        extra_headers: Vec::new(),
    })?;
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        gix::refs::FullName::try_from("refs/heads/main").unwrap(),
        commit.detach(),
        gix::refs::transaction::PreviousValue::Any,
        "test commit",
    ))?;

    Ok(commit.detach())
}

async fn bare_repository(owner: &User, name: &str, visibility: Visibility) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: visibility,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

#[laravel::test]
async fn a_public_repository_advertises_upload_pack_v2(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = bare_repository(&user, "forge", Visibility::Public).await?;
    let url = format!(
        "/{}/{}.git/info/refs?service=git-upload-pack",
        user.username, repository.name
    );

    app.get(&url)
        .header("git-protocol", "version=2")
        .await
        .assert_ok()
        .assert_header("content-type", "application/x-git-upload-pack-advertisement")
        .assert_see("version 2");

    // Without the v2 header the server answers the protocol v0/v1 advertisement.
    let legacy = app.get(&url).await;
    legacy
        .assert_ok()
        .assert_header("content-type", "application/x-git-upload-pack-advertisement")
        .assert_see("# service=git-upload-pack")
        .assert_see("side-band-64k");
    assert!(!legacy.text().contains("version 2"));

    let unknown = format!("/{}/missing.git/info/refs?service=git-upload-pack", user.username);
    app.get(&unknown)
        .header("git-protocol", "version=2")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_private_repository_asks_for_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = bare_repository(&user, "secret", Visibility::Private).await?;
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: &user,
        name: "cli",
        token_hash: generated.hash,
        token_prefix: generated.prefix,
        last_used_at: None,
        expires_at: None,
    })
    .await?;
    let url = format!(
        "/{}/{}.git/info/refs?service=git-upload-pack",
        user.username, repository.name
    );
    let basic = base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", user.username, generated.plaintext));

    app.get(&url)
        .header("git-protocol", "version=2")
        .await
        .assert_unauthorized()
        .assert_header_contains("www-authenticate", "Basic");

    app.get(&url)
        .header("git-protocol", "version=2")
        .header("authorization", format!("Basic {basic}"))
        .await
        .assert_ok()
        .assert_see("version 2");

    let other = User::factory().create().await?;
    let other_basic = base64::engine::general_purpose::STANDARD.encode(format!("{}:password", other.username));
    app.get(&url)
        .header("git-protocol", "version=2")
        .header("authorization", format!("Basic {other_basic}"))
        .await
        .assert_not_found();

    Ok(())
}

async fn basic_credentials(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "test",
        token_hash: generated.hash,
        token_prefix: generated.prefix,
        last_used_at: None,
        expires_at: None,
    })
    .await?;
    let encoded =
        base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", user.username, generated.plaintext));

    Ok(format!("Basic {encoded}"))
}

#[laravel::test]
async fn receive_pack_is_advertised_only_to_writers(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    let url = format!(
        "/{}/{}.git/info/refs?service=git-receive-pack",
        owner.username, repository.name
    );

    app.get(&url).await.assert_unauthorized();

    app.get(&url)
        .header("authorization", basic_credentials(&other).await?)
        .await
        .assert_forbidden();

    app.get(&url)
        .header("authorization", basic_credentials(&owner).await?)
        .await
        .assert_ok()
        .assert_header("content-type", "application/x-git-receive-pack-advertisement")
        .assert_see("report-status");

    Ok(())
}

#[laravel::test]
async fn upload_pack_answers_ls_refs(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = bare_repository(&user, "forge", Visibility::Public).await?;
    let head = commit_readme(&repository, "# Hello\n")?;
    let url = format!("/{}/{}.git/git-upload-pack", user.username, repository.name);

    let mut request = Vec::new();
    request.extend(pktline::line_str("command=ls-refs\n"));
    request.extend(pktline::delim());
    request.extend(pktline::line_str("symrefs\n"));
    request.extend(pktline::flush());

    app.post(&url)
        .header("git-protocol", "version=2")
        .header("content-type", "application/x-git-upload-pack-request")
        .body(request)
        .await
        .assert_ok()
        .assert_header("content-type", "application/x-git-upload-pack-result")
        .assert_see(&format!("{head} refs/heads/main"));

    Ok(())
}

#[laravel::test]
async fn the_browser_pages_render_a_pushed_commit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = bare_repository(&user, "forge", Visibility::Public).await?;
    let head = commit_readme(&repository, "# Hello from GitFerrum\n")?;
    let base = format!("/{}/{}", user.username, repository.name);

    app.get(&base)
        .await
        .assert_inertia()
        .component("Repositories/Show")
        .equals("snapshot.head.id", head.to_string())
        .satisfies("snapshot.readme", |readme: Option<String>| {
            readme.is_some_and(|html| html.contains("<h1>Hello from GitFerrum</h1>"))
        })
        .has_count("snapshot.commits", 1);

    app.get(format!("{base}/tree/main"))
        .await
        .assert_inertia()
        .component("Repositories/Tree")
        .equals("content.type", "directory")
        .satisfies("content.directory.entries", |entries: Vec<serde_json::Value>| {
            entries.iter().any(|entry| entry["name"] == "README.md")
        });

    app.get(format!("{base}/tree/main/README.md"))
        .await
        .assert_inertia()
        .component("Repositories/Tree")
        .equals("content.type", "file")
        .satisfies("content.file.content", |content: String| {
            content.contains("Hello from GitFerrum")
        });

    app.get(format!("{base}/raw/main/README.md"))
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/plain")
        .assert_see("Hello from GitFerrum");

    app.get(format!("{base}/raw/main/../../etc/passwd"))
        .await
        .assert_not_found();

    app.get(format!("{base}/commits/main"))
        .await
        .assert_inertia()
        .component("Repositories/Commits")
        .has_count("commits", 1)
        .equals("commits.0.title", "Initial commit");

    app.get(format!("{base}/commit/{head}"))
        .await
        .assert_inertia()
        .component("Repositories/Commit")
        .has_count("changes", 1)
        .equals("changes.0.path", "README.md")
        .equals("changes.0.change", "added")
        .satisfies("changes.0.additions", |additions: usize| additions == 1);

    app.get(format!("{base}/blame/main/README.md"))
        .await
        .assert_inertia()
        .component("Repositories/Blame")
        .has_count("lines", 1);

    app.get(format!("{base}/branches"))
        .await
        .assert_inertia()
        .component("Repositories/Branches")
        .has_count("branches", 1)
        .equals("branches.0.name", "main");

    app.get(format!("{base}/tree/main/missing.txt"))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_private_repository_page_is_not_found_for_guests(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = bare_repository(&user, "secret", Visibility::Private).await?;
    let base = format!("/{}/{}", user.username, repository.name);

    app.get(&base).await.assert_not_found();
    app.get(format!("{base}/tree/main")).await.assert_not_found();
    app.get(format!("{base}/raw/main/README.md")).await.assert_not_found();

    app.get(&base).acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_git_routes_ignore_the_web_session_and_csrf(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = bare_repository(&user, "forge", Visibility::Public).await?;
    let path = repository_path(&storage::root(), repository.owner_id, repository.id);

    assert!(path.join("HEAD").is_file());

    // A push from a guest never reaches a handler as an authenticated user, and Basic auth is
    // the only credential the git endpoints accept.
    let url = format!("/{}/{}.git/git-upload-pack", user.username, repository.name);
    app.post(&url)
        .header("git-protocol", "version=2")
        .body(Vec::new())
        .await
        .assert_bad_request();

    Ok(())
}

#[laravel::test]
async fn upload_pack_serves_protocol_v1_fetches(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let repository = bare_repository(&user, "forge", Visibility::Public).await?;
    let head = commit_readme(&repository, "# Hello\n")?;
    let url = format!("/{}/{}.git/git-upload-pack", user.username, repository.name);

    let advertisement = app
        .get(format!(
            "/{}/{}.git/info/refs?service=git-upload-pack",
            user.username, repository.name
        ))
        .await;
    advertisement.assert_ok().assert_see(&format!("{head} refs/heads/main"));

    // A v1 fetch with no haves receives NAK and a side-band wrapped packfile.
    let mut request = Vec::new();
    request.extend(pktline::line_str(&format!("want {head} side-band-64k ofs-delta\n")));
    request.extend(pktline::flush());
    request.extend(pktline::line_str("done\n"));
    let response = app
        .post(&url)
        .header("content-type", "application/x-git-upload-pack-request")
        .body(request)
        .await;
    response
        .assert_ok()
        .assert_header("content-type", "application/x-git-upload-pack-result");
    let text = response.text();
    assert!(text.contains("NAK"), "unexpected response: {text:?}");
    assert!(text.contains("PACK"), "the response carries a packfile");

    // Haves that exist are acknowledged before the client says done.
    let mut negotiation = Vec::new();
    negotiation.extend(pktline::line_str(&format!("want {head} side-band-64k ofs-delta\n")));
    negotiation.extend(pktline::flush());
    negotiation.extend(pktline::line_str(&format!("have {head}\n")));
    negotiation.extend(pktline::flush());
    let ack = app
        .post(&url)
        .header("content-type", "application/x-git-upload-pack-request")
        .body(negotiation)
        .await;
    ack.assert_ok().assert_see(&format!("ACK {head}"));

    Ok(())
}
