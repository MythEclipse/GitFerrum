use laravel::http::client as http_client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::git::storage;
use app::git::{engine, transport::pktline};
use app::metrics;
use app::models::{Repository, User, Visibility, Webhook};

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

fn commit_readme(repository: &Repository, content: &str) -> laravel::Result<()> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = repo.write_blob(content.as_bytes())?.detach();
    let tree = repo
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: "README.md".into(),
                oid: blob,
            }],
        })?
        .detach();
    let signature = gix::actor::Signature {
        name: "Ada Lovelace".into(),
        email: "ada@example.com".into(),
        time: gix::date::Time {
            seconds: 1_700_000_000,
            offset: 0,
        },
    };
    let commit = repo
        .write_object(&gix::objs::Commit {
            tree,
            parents: Default::default(),
            author: signature.clone(),
            committer: signature,
            encoding: None,
            message: "Initial commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        gix::refs::FullName::try_from("refs/heads/main").unwrap(),
        commit,
        gix::refs::transaction::PreviousValue::Any,
        "test commit",
    ))?;

    Ok(())
}

/// The value of one `name{labels}` line in the rendered metrics text.
fn metric_value(text: &str, prefix: &str) -> u64 {
    text.lines()
        .find(|line| line.starts_with(prefix))
        .and_then(|line| line.rsplit(' ').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| panic!("no metric line starting with `{prefix}` in:\n{text}"))
}

#[laravel::test]
async fn metrics_endpoint_reports_prometheus_text_and_counts_requests(app: Application) -> laravel::Result<()> {
    let before = metrics::get().http_requests();
    let response = app.get("/metrics").await;
    let text = response
        .assert_ok()
        .assert_header("content-type", "text/plain; version=0.0.4; charset=utf-8")
        .text();
    assert!(text.contains("# TYPE gitferrum_http_requests_total counter"));
    assert!(text.contains("# TYPE gitferrum_http_responses_total counter"));
    let requests = metric_value(&text, "gitferrum_http_requests_total ");
    assert!(requests >= before, "the handler renders before this request is counted");
    assert!(metric_value(&text, "gitferrum_process_start_time_seconds ") > 0);

    let second = app.get("/metrics").await.text();
    assert!(metric_value(&second, "gitferrum_http_requests_total ") > requests);
    app.get("/no-such-page-here").await.assert_not_found();
    let after = metrics::render();
    assert!(metric_value(&after, "gitferrum_http_responses_total{status=\"4xx\"}") >= 1);
    assert!(metric_value(&after, "gitferrum_http_responses_total{status=\"2xx\"}") >= 1);
    // The latency histogram covers every request and is cumulative up to +Inf.
    assert!(after.contains("# TYPE gitferrum_http_request_latency_seconds histogram"));
    let count = metric_value(&after, "gitferrum_http_request_latency_seconds_count ");
    assert_eq!(count, metrics::get().http_latency_count());
    assert_eq!(
        metric_value(&after, "gitferrum_http_request_latency_seconds_bucket{le=\"+Inf\"} "),
        count
    );
    let first_bucket = metric_value(&after, "gitferrum_http_request_latency_seconds_bucket{le=\"0.005\"} ");
    let five_seconds = metric_value(&after, "gitferrum_http_request_latency_seconds_bucket{le=\"5\"} ");
    assert!(first_bucket <= five_seconds && five_seconds <= count);

    Ok(())
}

#[laravel::test]
async fn git_lfs_and_webhook_work_bumps_their_counters(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = bare_repository(&owner, "forge", Visibility::Public).await?;
    commit_readme(&repository, "# Hello\n")?;

    let uploads_before = metrics::get().upload_packs();
    let mut request = Vec::new();
    request.extend(pktline::line_str("command=ls-refs\n"));
    request.extend(pktline::delim());
    request.extend(pktline::line_str("symrefs\n"));
    request.extend(pktline::flush());
    app.post(format!("/{}/forge.git/git-upload-pack", owner.username))
        .header("git-protocol", "version=2")
        .header("content-type", "application/x-git-upload-pack-request")
        .body(request)
        .await
        .assert_ok();
    assert!(metrics::get().upload_packs() > uploads_before);

    let receives_before = metrics::get().receive_packs();
    app.post(format!("/{}/forge.git/git-receive-pack", owner.username))
        .await
        .assert_unauthorized();
    assert!(metrics::get().receive_packs() > receives_before);

    let content = b"lfs object counted\n";
    let oid = app::git::lfs::oid_of(content);
    let lfs_before = metrics::get().lfs_uploads();
    let authorization = format!(
        "Basic {}",
        base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            format!("{}:password", owner.username)
        )
    );
    app.put(format!("/{}/forge.git/info/lfs/objects/{oid}", owner.username))
        .header("authorization", authorization)
        .body(content.to_vec())
        .await
        .assert_ok();
    assert!(metrics::get().lfs_uploads() > lfs_before);
    let rendered = metrics::render();
    assert!(metric_value(&rendered, "gitferrum_lfs_upload_bytes_total ") >= content.len() as u64);

    let _http = http_client::fake().with(
        "hooks.example.com/*",
        http_client::response().status(200).json(json!({ "ok": true })),
    );
    create!(Webhook {
        repository: &repository,
        url: "https://hooks.example.com/x",
        secret: None,
        events: Webhook::encode_events(&["issue_opened".to_owned()]),
        active: true,
    })
    .await?;
    let deliveries_before = metrics::get().webhook_deliveries();
    app.post(format!("/{}/forge/issues", owner.username))
        .acting_as(&owner)
        .form([("title", "Count me"), ("body", "")])
        .await
        .assert_redirect();
    assert!(metrics::get().webhook_deliveries() > deliveries_before);

    Ok(())
}
