use gix::hash::ObjectId;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{Repository, User, Visibility};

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

async fn bare_repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    let repository = create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;

    Ok(repository)
}

fn tree_entry(name: &str, kind: gix::objs::tree::EntryKind, oid: ObjectId) -> gix::objs::tree::Entry {
    gix::objs::tree::Entry {
        mode: kind.into(),
        filename: gix::bstr::BString::from(name.to_owned()),
        oid,
    }
}

/// Commits `.github/ISSUE_TEMPLATE/<name>` files (byte content) on `reference`.
fn commit_templates(repository: &Repository, reference: &str, files: &[(&str, &str)]) -> laravel::Result<ObjectId> {
    let repo = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let mut entries = Vec::new();
    for (name, content) in files {
        let blob = repo.write_blob(content.as_bytes())?.detach();
        entries.push(tree_entry(name, gix::objs::tree::EntryKind::Blob, blob));
    }
    let templates = repo.write_object(&gix::objs::Tree { entries })?.detach();
    let github = repo
        .write_object(&gix::objs::Tree {
            entries: vec![tree_entry(
                "ISSUE_TEMPLATE",
                gix::objs::tree::EntryKind::Tree,
                templates,
            )],
        })?
        .detach();
    let root = repo
        .write_object(&gix::objs::Tree {
            entries: vec![tree_entry(".github", gix::objs::tree::EntryKind::Tree, github)],
        })?
        .detach();
    let commit = repo
        .write_object(&gix::objs::Commit {
            tree: root,
            parents: Default::default(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: "Add issue templates\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        gix::refs::FullName::try_from(reference.to_owned()).unwrap(),
        commit,
        gix::refs::transaction::PreviousValue::Any,
        "test commit",
    ))?;

    Ok(commit)
}

#[laravel::test]
async fn issue_create_offers_templates_from_the_default_branch(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let repository = bare_repository(&alice, "forge").await?;
    commit_templates(
        &repository,
        "refs/heads/main",
        &[
            (
                "bug.md",
                "---\nname: Bug report\ntitle: '[Bug]'\nlabels: bug\n---\n\nWhat happened?\n",
            ),
            ("feature.md", "Describe the feature.\n"),
            ("notes.txt", "not a template\n"),
        ],
    )?;

    let page = app
        .get(format!("/{}/forge/issues/new", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia();
    page.has_count("templates", 2)
        .equals("templates.0.id", "bug")
        .equals("templates.0.name", "Bug report")
        .equals("templates.0.title", "[Bug]")
        .equals("templates.1.id", "feature")
        .equals("templates.1.name", "feature");
    assert_eq!(page.prop("templates.1.title"), Some(&serde_json::Value::Null));
    assert!(
        page.prop("templates.0.body")
            .and_then(|value| value.as_str())
            .is_some_and(|body| body.contains("What happened?"))
    );

    Ok(())
}

#[laravel::test]
async fn repositories_without_templates_or_on_another_branch_offer_none(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let empty = bare_repository(&alice, "empty").await?;
    let _ = empty;
    app.get(format!("/{}/empty/issues/new", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("templates", 0);

    // Templates on main don't count once the default branch is trunk.
    let moved = bare_repository(&alice, "moved").await?;
    commit_templates(&moved, "refs/heads/main", &[("bug.md", "What happened?\n")])?;
    let mut moved = moved;
    update!(moved {
        default_branch: "trunk"
    })
    .await?;
    app.get(format!("/{}/moved/issues/new", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("templates", 0);

    // A template on the real default branch is found.
    commit_templates(&moved, "refs/heads/trunk", &[("question.md", "Ask away.\n")])?;
    app.get(format!("/{}/moved/issues/new", alice.username))
        .acting_as(&alice)
        .await
        .assert_inertia()
        .has_count("templates", 1)
        .equals("templates.0.id", "question")
        .equals("templates.0.name", "question");

    Ok(())
}
