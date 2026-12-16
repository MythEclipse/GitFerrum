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

fn source_repository(path: &std::path::Path) -> laravel::Result<gix::hash::ObjectId> {
    let repo = gix::init_bare(path)?;
    let blob = repo.write_blob(b"imported\n")?.detach();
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
            message: "Imported commit\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let name = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    repo.edit_reference(gix::refs::transaction::RefEdit::update(
        name,
        commit,
        gix::refs::transaction::PreviousValue::MustNotExist,
        "import commit",
    ))?;

    Ok(commit)
}

#[laravel::test]
async fn repo_import_copies_a_bare_repository_into_storage(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let source = std::env::temp_dir().join(format!("gitferrum-import-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&source);
    let commit = source_repository(&source)?;

    app.command(&format!(
        "repo:import {} imported {} --visibility private",
        owner.username,
        source.display()
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("Imported");

    let repository = Repository::first_where(Repository::owner_id.eq(owner.id) & Repository::name.eq("imported"))
        .await?
        .expect("the imported repository exists");
    assert_eq!(repository.visibility, Visibility::Private);
    assert!(repository.pushed_at.is_some());
    let target = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    assert_eq!(
        target.find_reference("refs/heads/main")?.id().detach(),
        commit,
        "the imported branch points at the same commit"
    );

    // Importing the same name again is refused.
    app.command(&format!("repo:import {} imported {}", owner.username, source.display()))
        .await
        .assert_failed();

    // A path that is not a bare repository is refused.
    let empty = std::env::temp_dir().join(format!("gitferrum-not-bare-{}", std::process::id()));
    std::fs::create_dir_all(&empty)?;
    app.command(&format!("repo:import {} other {}", owner.username, empty.display()))
        .await
        .assert_failed();

    let _ = std::fs::remove_dir_all(&source);
    let _ = std::fs::remove_dir_all(&empty);

    Ok(())
}
