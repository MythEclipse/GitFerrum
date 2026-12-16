use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use gix::hash::ObjectId;

use app::git::browse;
use app::git::engine;
use app::git::transport::receive_pack::{self, BranchRule, PushPolicy};
use app::git::transport::{pack, pktline, upload_pack};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn zero() -> ObjectId {
    ObjectId::from_hex(b"0000000000000000000000000000000000000000").unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "gitferrum-{}-{name}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();

    path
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

/// Creates a bare repository that stands in for a client's local clone, holding one commit.
fn source_repo(name: &str) -> (PathBuf, gix::Repository) {
    let root = scratch(name);
    let path = root.join("source.git");
    let repo = gix::init_bare(&path).unwrap();

    (root, repo)
}

fn commit(repo: &gix::Repository, parent: Option<ObjectId>, message: &str, readme: &str) -> ObjectId {
    let blob = repo.write_blob(readme.as_bytes()).unwrap().detach();
    let tree = gix::objs::Tree {
        entries: vec![gix::objs::tree::Entry {
            mode: gix::objs::tree::EntryKind::Blob.into(),
            filename: "README.md".into(),
            oid: blob,
        }],
    };
    let tree = repo.write_object(&tree).unwrap().detach();
    let commit = gix::objs::Commit {
        tree,
        parents: parent.into_iter().collect(),
        author: signature(),
        committer: signature(),
        encoding: None,
        message: message.into(),
        extra_headers: Vec::new(),
    };

    repo.write_object(&commit).unwrap().detach()
}

fn pack_for(source: &gix::Repository, tip: ObjectId) -> Vec<u8> {
    let objects = pack::objects_to_send(source, &[tip], &[], false).unwrap();

    pack::build_pack(source, objects).unwrap()
}

fn push_body(old: ObjectId, new: ObjectId, name: &str, pack: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    let command = format!("{old} {new} {name}\0report-status\n");
    body.extend(pktline::line_str(&command));
    body.extend(pktline::flush());
    body.extend_from_slice(pack);

    body
}

#[test]
fn pkt_lines_round_trip() {
    let mut bytes = pktline::line_str("hello\n");
    bytes.extend(pktline::delim());
    bytes.extend(pktline::flush());

    let mut reader = pktline::Reader::new(&bytes);
    assert!(matches!(
        reader.next().unwrap(),
        Some(pktline::Packet::Data(b"hello\n"))
    ));
    assert_eq!(reader.next().unwrap(), Some(pktline::Packet::Delim));
    assert_eq!(reader.next().unwrap(), Some(pktline::Packet::Flush));
}

#[test]
fn an_oversized_pkt_line_is_rejected() {
    let mut reader = pktline::Reader::new(b"ffff");
    let error = reader.next().unwrap_err();
    assert_eq!(error.to_string(), "pkt-line exceeds 65520 bytes");
}

#[test]
fn a_push_creates_the_branch() {
    let root = scratch("push");
    let (_, source) = source_repo("push-source");
    let head = commit(&source, None, "Initial commit\n", "hello\n");
    let pack = pack_for(&source, head);

    let _ = engine::init_bare(&root, 7, 1);
    let target = root.join("users").join("7").join("1.git");

    let body = push_body(zero(), head, "refs/heads/main", &pack);
    let push = receive_pack::handle(&target, &body, "test push", &PushPolicy::default()).unwrap();

    let report = String::from_utf8_lossy(&push.report);
    assert!(report.contains("unpack ok"), "report was {report}");
    assert!(report.contains("ok refs/heads/main"), "report was {report}");
    assert_eq!(push.updated, vec!["refs/heads/main".to_owned()]);

    let repo = gix::open(&target).unwrap();
    let branches = engine::branches(&repo).unwrap();
    assert_eq!(branches.len(), 1);
    assert_eq!(branches[0].short_name, "main");
    assert_eq!(branches[0].target, head);
}

#[test]
fn a_push_rejects_a_non_fast_forward_update() {
    let root = scratch("non-ff");
    let (_, source) = source_repo("non-ff-source");
    let first = commit(&source, None, "First\n", "one\n");
    let second = commit(&source, Some(first), "Second\n", "two\n");
    let divergent = commit(&source, Some(first), "Divergent\n", "three\n");

    let _ = engine::init_bare(&root, 7, 2);
    let target = root.join("users").join("7").join("2.git");

    let pack = pack_for(&source, second);
    receive_pack::handle(
        &target,
        &push_body(zero(), second, "refs/heads/main", &pack),
        "push",
        &PushPolicy::default(),
    )
    .unwrap();

    let pack = pack_for(&source, divergent);
    let push = receive_pack::handle(
        &target,
        &push_body(second, divergent, "refs/heads/main", &pack),
        "push",
        &PushPolicy::default(),
    )
    .unwrap();

    let report = String::from_utf8_lossy(&push.report);
    assert!(
        report.contains("ng refs/heads/main non-fast-forward"),
        "report was {report}"
    );
    assert!(push.updated.is_empty());

    let repo = gix::open(&target).unwrap();
    assert_eq!(engine::branches(&repo).unwrap()[0].target, second);
}

#[test]
fn a_push_with_a_zero_target_deletes_the_branch() {
    let root = scratch("delete");
    let (_, source) = source_repo("delete-source");
    let head = commit(&source, None, "Initial\n", "hello\n");
    let pack = pack_for(&source, head);

    let _ = engine::init_bare(&root, 7, 3);
    let target = root.join("users").join("7").join("3.git");
    receive_pack::handle(
        &target,
        &push_body(zero(), head, "refs/heads/main", &pack),
        "push",
        &PushPolicy::default(),
    )
    .unwrap();

    let push = receive_pack::handle(
        &target,
        &push_body(head, zero(), "refs/heads/main", &[]),
        "push",
        &PushPolicy::default(),
    )
    .unwrap();

    let report = String::from_utf8_lossy(&push.report);
    assert!(report.contains("ok refs/heads/main"), "report was {report}");
    let repo = gix::open(&target).unwrap();
    assert!(engine::branches(&repo).unwrap().is_empty());
}

#[test]
fn a_push_with_a_stale_old_value_is_rejected() {
    let root = scratch("stale");
    let (_, source) = source_repo("stale-source");
    let head = commit(&source, None, "Initial\n", "hello\n");
    let pack = pack_for(&source, head);

    let _ = engine::init_bare(&root, 7, 4);
    let target = root.join("users").join("7").join("4.git");

    let body = push_body(zero(), head, "refs/heads/main", &pack);
    receive_pack::handle(&target, &body, "push", &PushPolicy::default()).unwrap();

    let second = commit(&source, Some(head), "Second\n", "bye\n");
    let pack = pack_for(&source, second);
    let body = push_body(zero(), second, "refs/heads/main", &pack);
    let push = receive_pack::handle(&target, &body, "push", &PushPolicy::default()).unwrap();

    let report = String::from_utf8_lossy(&push.report);
    assert!(report.contains("ng refs/heads/main stale info"), "report was {report}");
}

#[test]
fn ls_refs_lists_the_branch() {
    let root = scratch("ls-refs");
    let (_, source) = source_repo("ls-refs-source");
    let head = commit(&source, None, "Initial\n", "hello\n");
    let pack = pack_for(&source, head);

    let _ = engine::init_bare(&root, 7, 5);
    let target = root.join("users").join("7").join("5.git");
    receive_pack::handle(
        &target,
        &push_body(zero(), head, "refs/heads/main", &pack),
        "push",
        &PushPolicy::default(),
    )
    .unwrap();

    let repo = gix::open(&target).unwrap();
    let mut request = Vec::new();
    request.extend(pktline::line_str("command=ls-refs\n"));
    request.extend(pktline::delim());
    request.extend(pktline::line_str("peel\n"));
    request.extend(pktline::line_str("symrefs\n"));
    request.extend(pktline::flush());

    let response = upload_pack::handle(&repo, &request).unwrap();
    let text = String::from_utf8_lossy(&response);
    assert!(text.contains(&format!("{head} refs/heads/main")), "response was {text}");
    assert!(text.contains("symref-target:refs/heads/main"), "response was {text}");
}

#[test]
fn fetch_sends_a_packfile_with_the_wanted_objects() {
    let root = scratch("fetch");
    let (_, source) = source_repo("fetch-source");
    let head = commit(&source, None, "Initial\n", "hello\n");
    let pack = pack_for(&source, head);

    let _ = engine::init_bare(&root, 7, 6);
    let target = root.join("users").join("7").join("6.git");
    receive_pack::handle(
        &target,
        &push_body(zero(), head, "refs/heads/main", &pack),
        "push",
        &PushPolicy::default(),
    )
    .unwrap();

    let repo = gix::open(&target).unwrap();
    let mut request = Vec::new();
    request.extend(pktline::line_str("command=fetch\n"));
    request.extend(pktline::delim());
    request.extend(pktline::line_str("thin-pack\n"));
    request.extend(pktline::line_str("ofs-delta\n"));
    request.extend(pktline::line_str(&format!("want {head}\n")));
    request.extend(pktline::line_str("done\n"));
    request.extend(pktline::flush());

    let response = upload_pack::handle(&repo, &request).unwrap();
    let mut reader = pktline::Reader::new(&response);
    let mut chunks = Vec::new();
    while let Some(packet) = reader.next().unwrap() {
        if let pktline::Packet::Data(payload) = packet
            && payload.first() == Some(&1)
        {
            chunks.extend_from_slice(&payload[1..]);
        }
    }

    assert!(
        chunks.starts_with(b"PACK"),
        "pack data starts with {:?}",
        chunks.get(..4)
    );
}

#[test]
fn history_walks_the_pushed_commits() {
    let root = scratch("history");
    let (_, source) = source_repo("history-source");
    let first = commit(&source, None, "First\n", "one\n");
    let second = commit(&source, Some(first), "Second\n", "two\n");
    let pack = pack_for(&source, second);

    let _ = engine::init_bare(&root, 7, 7);
    let target = root.join("users").join("7").join("7.git");
    receive_pack::handle(
        &target,
        &push_body(zero(), second, "refs/heads/main", &pack),
        "push",
        &PushPolicy::default(),
    )
    .unwrap();

    let repo = gix::open(&target).unwrap();
    let (commits, has_more) = browse::history(&repo, second, 0, 10).unwrap();
    assert!(!has_more);
    let titles: Vec<&str> = commits.iter().map(|commit| commit.title.as_str()).collect();
    assert_eq!(titles, vec!["Second", "First"]);

    let changes = browse::diff_commits(&repo, Some(first), second).unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].path, "README.md");
    assert_eq!(changes[0].change, "modified");
    assert_eq!(changes[0].additions, 1);
    assert_eq!(changes[0].deletions, 1);
}

#[test]
fn protected_branches_refuse_deletions_and_non_admin_pushes() {
    let root = scratch("protected");
    let (_, source) = source_repo("protected-source");
    let head = commit(&source, None, "Initial commit\n", "hello\n");
    let pack = pack_for(&source, head);

    let _ = engine::init_bare(&root, 7, 5);
    let target = root.join("users").join("7").join("5.git");
    let body = push_body(zero(), head, "refs/heads/main", &pack);
    receive_pack::handle(&target, &body, "push", &PushPolicy::default()).unwrap();

    let rule = BranchRule {
        pattern: "main".to_owned(),
        restrict_pushes: true,
        allow_deletions: false,
    };
    let non_admin = PushPolicy {
        admin: false,
        rules: vec![rule.clone()],
    };
    let admin = PushPolicy {
        admin: true,
        rules: vec![rule],
    };

    let second = commit(&source, Some(head), "Second\n", "bye\n");
    let pack = pack_for(&source, second);
    let body = push_body(head, second, "refs/heads/main", &pack);
    let push = receive_pack::handle(&target, &body, "push", &non_admin).unwrap();
    let report = String::from_utf8_lossy(&push.report);
    assert!(
        report.contains("ng refs/heads/main protected branch: only administrators can push"),
        "report was {report}"
    );
    assert!(push.updated.is_empty());

    let body = push_body(head, second, "refs/heads/main", &pack);
    let push = receive_pack::handle(&target, &body, "push", &admin).unwrap();
    let report = String::from_utf8_lossy(&push.report);
    assert!(report.contains("ok refs/heads/main"), "report was {report}");

    let body = push_body(second, zero(), "refs/heads/main", &[]);
    let push = receive_pack::handle(&target, &body, "push", &admin).unwrap();
    let report = String::from_utf8_lossy(&push.report);
    assert!(
        report.contains("ng refs/heads/main protected branch: deletion is not allowed"),
        "report was {report}"
    );

    let repo = gix::open(&target).unwrap();
    let branches = engine::branches(&repo).unwrap();
    assert_eq!(branches[0].target, second, "the branch keeps its commit");
}

#[test]
fn branch_protection_globs_cover_matching_branches() {
    let root = scratch("protected-glob");
    let (_, source) = source_repo("protected-glob-source");
    let head = commit(&source, None, "Release\n", "hello\n");
    let pack = pack_for(&source, head);

    let _ = engine::init_bare(&root, 7, 6);
    let target = root.join("users").join("7").join("6.git");
    let policy = PushPolicy {
        admin: false,
        rules: vec![BranchRule {
            pattern: "release/*".to_owned(),
            restrict_pushes: true,
            allow_deletions: false,
        }],
    };

    let body = push_body(zero(), head, "refs/heads/release/1.0", &pack);
    let push = receive_pack::handle(&target, &body, "push", &policy).unwrap();
    let report = String::from_utf8_lossy(&push.report);
    assert!(
        report.contains("ng refs/heads/release/1.0 protected branch: only administrators can push"),
        "report was {report}"
    );

    let body = push_body(zero(), head, "refs/heads/main", &pack);
    let push = receive_pack::handle(&target, &body, "push", &policy).unwrap();
    let report = String::from_utf8_lossy(&push.report);
    assert!(report.contains("ok refs/heads/main"), "report was {report}");
}
