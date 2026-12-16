use laravel::model::create;
use laravel::testing::prelude::*;

use app::git::{engine, storage};
use app::models::{Repository, User, Visibility};

fn count_loose(objects: &std::path::Path) -> usize {
    let mut count = 0;
    for entry in std::fs::read_dir(objects).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.len() == 2 && entry.file_type().unwrap().is_dir() {
            count += std::fs::read_dir(entry.path()).unwrap().count();
        }
    }
    count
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

#[laravel::test]
async fn repack_packs_loose_objects_and_removes_the_loose_files(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let repository = create!(Repository::factory() {
        owner: &owner,
        name: "packed",
        visibility: Visibility::Private,
    })
    .await?;
    engine::init_bare(&storage::root(), repository.owner_id, repository.id)?;
    let target = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let blob = target.write_blob(b"hello\n")?.detach();
    let tree = target
        .write_object(&gix::objs::Tree {
            entries: vec![gix::objs::tree::Entry {
                mode: gix::objs::tree::EntryKind::Blob.into(),
                filename: gix::bstr::BString::from("README.md"),
                oid: blob,
            }],
        })?
        .detach();
    let commit = target
        .write_object(&gix::objs::Commit {
            tree,
            parents: Default::default(),
            author: signature(),
            committer: signature(),
            encoding: None,
            message: "first\n".into(),
            extra_headers: Vec::new(),
        })?
        .detach();
    let full = gix::refs::FullName::try_from("refs/heads/main").unwrap();
    target.edit_reference(gix::refs::transaction::RefEdit::update(
        full,
        gix::refs::Target::Object(commit),
        gix::refs::transaction::PreviousValue::MustNotExist,
        "first",
    ))?;
    let objects = target.path().join("objects");
    assert_eq!(count_loose(&objects), 3);

    // Unknown repositories fail.
    app.command(&format!("repo:repack {} missing", owner.username))
        .await
        .assert_failed();

    app.command(&format!("repo:repack {} packed", owner.username))
        .await
        .assert_successful()
        .assert_error_output_contains("packed 3 objects");

    let pack_dir = objects.join("pack");
    let packs: Vec<_> = std::fs::read_dir(&pack_dir)?
        .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert!(
        packs
            .iter()
            .any(|name| name.starts_with("pack-") && name.ends_with(".pack"))
    );
    assert!(
        packs
            .iter()
            .any(|name| name.starts_with("pack-") && name.ends_with(".idx"))
    );
    assert_eq!(count_loose(&objects), 0);

    // A fresh handle reads the commit and the blob out of the new pack.
    let fresh = engine::open(&storage::root(), repository.owner_id, repository.id)?;
    let found = fresh.find_commit(commit)?;
    assert_eq!(found.message()?.summary().to_string(), "first");
    let object = fresh.find_object(blob)?;
    assert_eq!(&object.data[..], b"hello\n");

    // Running again finds nothing loose.
    app.command(&format!("repo:repack {} packed", owner.username))
        .await
        .assert_successful()
        .assert_error_output_contains("no loose objects to repack");

    Ok(())
}
