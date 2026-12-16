use gix::hash::ObjectId;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::transport::{pack, pktline};
use app::git::{engine, storage};
use app::models::{PersonalAccessToken, Repository, User, Visibility, WorkflowJob, WorkflowRun, WorkflowStatus};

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

fn write_tree(
    repo: &gix::Repository,
    entries: Vec<(&str, gix::objs::tree::EntryKind, ObjectId)>,
) -> laravel::Result<ObjectId> {
    let mut entries: Vec<gix::objs::tree::Entry> = entries
        .into_iter()
        .map(|(name, kind, oid)| gix::objs::tree::Entry {
            mode: kind.into(),
            filename: gix::bstr::BString::from(name),
            oid,
        })
        .collect();
    entries.sort_by(|left, right| left.filename.cmp(&right.filename));

    Ok(repo.write_object(&gix::objs::Tree { entries })?.detach())
}

fn zero() -> ObjectId {
    ObjectId::from_hex(b"0000000000000000000000000000000000000000").unwrap()
}

fn base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for chunk in input.chunks(3) {
        let bytes = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        output.push(TABLE[(bytes[0] >> 2) as usize] as char);
        output.push(TABLE[(((bytes[0] & 0x03) << 4) | (bytes[1] >> 4)) as usize] as char);
        output.push(if chunk.len() > 1 {
            TABLE[(((bytes[1] & 0x0f) << 2) | (bytes[2] >> 6)) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            TABLE[(bytes[2] & 0x3f) as usize] as char
        } else {
            '='
        });
    }

    output
}

fn push_body(old: ObjectId, new: ObjectId, name: &str, pack: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    let command = format!("{old} {new} {name}\0report-status\n");
    body.extend(pktline::line_str(&command));
    body.extend(pktline::flush());
    body.extend_from_slice(pack);

    body
}

/// Seeds a repository whose main branch holds a push-triggered workflow definition.
async fn seeded_repository(owner: &User) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: "forge",
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let readme = repo.write_blob(b"hello\n")?.detach();
    let workflow = repo
        .write_blob(br#"{"name": "CI", "jobs": ["build"], "on": ["push"]}"#)?
        .detach();
    let workflows = write_tree(&repo, vec![("ci.json", gix::objs::tree::EntryKind::Blob, workflow)])?;
    let gitferrum = write_tree(&repo, vec![("workflows", gix::objs::tree::EntryKind::Tree, workflows)])?;
    let root = write_tree(
        &repo,
        vec![
            ("README.md", gix::objs::tree::EntryKind::Blob, readme),
            (".gitferrum", gix::objs::tree::EntryKind::Tree, gitferrum),
        ],
    )?;
    let id = repo
        .write_object(&gix::objs::Commit {
            tree: root,
            parents: Vec::new().into(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: "Initial commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let name = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        name,
        id,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "seed",
    ))?;

    Ok(repository)
}

async fn user_token(user: &User) -> laravel::Result<String> {
    let generated = PersonalAccessToken::generate();
    create!(PersonalAccessToken {
        user: user,
        name: "push",
        token_hash: generated.hash.clone(),
        token_prefix: generated.prefix.clone(),
        last_used_at: None,
        expires_at: None,
    })
    .await?;

    Ok(generated.plaintext)
}

#[laravel::test]
async fn pushing_a_branch_starts_the_workflows_that_listen_to_push(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let repository = seeded_repository(&alice).await?;
    let token = user_token(&alice).await?;
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let main = engine::resolve_commit(&repo, "refs/heads/main")?.expect("main exists");

    // Build a new commit on top of main without moving any reference yet.
    let readme = repo.write_blob(b"updated\n")?.detach();
    let readme_tree = write_tree(&repo, vec![("README.md", gix::objs::tree::EntryKind::Blob, readme)])?;
    let blob = repo
        .write_blob(br#"{"name": "CI", "jobs": ["build"], "on": ["push"]}"#)?
        .detach();
    let workflows = write_tree(&repo, vec![("ci.json", gix::objs::tree::EntryKind::Blob, blob)])?;
    let gitferrum = write_tree(&repo, vec![("workflows", gix::objs::tree::EntryKind::Tree, workflows)])?;
    let tree = write_tree(
        &repo,
        vec![
            ("README.md", gix::objs::tree::EntryKind::Blob, readme),
            (".gitferrum", gix::objs::tree::EntryKind::Tree, gitferrum),
        ],
    )?;
    let new_commit = repo
        .write_object(&gix::objs::Commit {
            tree,
            parents: vec![main].into(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: "Feature branch commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let objects = pack::objects_to_send(&repo, &[new_commit], &[main], false)?;
    let pack_bytes = pack::build_pack(&repo, objects)?;
    let body = push_body(zero(), new_commit, "refs/heads/feature", &pack_bytes);
    let credentials = base64(format!("{}:{}", alice.username, token).as_bytes());

    let response = app
        .post(format!("/{}/forge.git/git-receive-pack", alice.username))
        .header("authorization", format!("Basic {credentials}"))
        .body(body)
        .await;
    response.assert_ok();
    assert!(
        response.text().contains("unpack ok"),
        "response was {}",
        response.text()
    );

    // The push started the workflow for the new branch, attributed to the pusher.
    let run = WorkflowRun::first_where(WorkflowRun::repository_id.eq(repository.id))
        .await?
        .expect("the push started a workflow run");
    assert_eq!(run.workflow_name, "CI");
    assert_eq!(run.event, "push");
    assert_eq!(run.reference, "feature");
    assert_eq!(run.sha, new_commit.to_string());
    assert_eq!(run.status, WorkflowStatus::Queued);
    assert_eq!(run.created_by_id, Some(alice.id));
    let job = WorkflowJob::first_where(WorkflowJob::workflow_run_id.eq(run.id))
        .await?
        .expect("the run has its job queued");
    assert_eq!(job.name, "build");
    assert_eq!(job.status, WorkflowStatus::Queued);

    // A push-only workflow cannot be started manually.
    let base = format!("/{}/forge", alice.username);
    app.post(format!("{base}/actions/runs"))
        .acting_as(&alice)
        .form([("workflow", "CI"), ("reference", "")])
        .await
        .assert_redirect();
    assert_eq!(
        WorkflowRun::query()
            .filter(WorkflowRun::repository_id.eq(repository.id) & WorkflowRun::event.eq("manual"))
            .count()
            .await?,
        0
    );

    Ok(())
}
