use std::collections::{HashSet, VecDeque};
use std::sync::atomic::AtomicBool;

use gix::hash::ObjectId;
use gix::objs::Kind;
use gix_pack::data::Version;

use crate::git::engine;
use crate::git::error::GitError;

/// Every object reachable from `roots` through commits, tags, and trees. Submodule entries
/// point at commits in another repository and are deliberately not followed.
fn reachable(repo: &gix::Repository, roots: &[ObjectId]) -> Result<HashSet<ObjectId>, GitError> {
    let mut seen = HashSet::new();
    let mut queue: VecDeque<ObjectId> = roots.iter().copied().collect();
    let mut children = Vec::new();

    while let Some(id) = queue.pop_front() {
        if !seen.insert(id) {
            continue;
        }
        let object = match repo.try_find_object(id)? {
            Some(object) => object,
            None => continue,
        };
        children.clear();
        collect_children(object, &mut children)?;
        queue.extend(children.iter().copied());
    }

    Ok(seen)
}

/// All objects reachable from `roots` that aren't already in `present`. `present` is expected to
/// be closed under reachability, which makes the skip below safe.
fn reachable_missing(
    repo: &gix::Repository,
    roots: &[ObjectId],
    present: &HashSet<ObjectId>,
) -> Result<Vec<ObjectId>, GitError> {
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    let mut queue: VecDeque<ObjectId> = roots.iter().copied().collect();
    let mut children = Vec::new();

    while let Some(id) = queue.pop_front() {
        if present.contains(&id) || !seen.insert(id) {
            continue;
        }
        let object = match repo.try_find_object(id)? {
            Some(object) => object,
            None => continue,
        };
        found.push(object.id);
        children.clear();
        collect_children(object, &mut children)?;
        queue.extend(children.iter().copied());
    }

    Ok(found)
}

fn collect_children(object: gix::Object<'_>, children: &mut Vec<ObjectId>) -> Result<(), GitError> {
    match object.kind {
        Kind::Commit => {
            let commit = object.into_commit();
            children.push(commit.tree_id()?.detach());
            children.extend(commit.parent_ids().map(|id| id.detach()));
        }
        Kind::Tree => {
            for entry in object.into_tree().iter() {
                let entry = entry?;
                if entry.kind() == gix::objs::tree::EntryKind::Commit {
                    continue;
                }
                children.push(entry.object_id());
            }
        }
        Kind::Tag => {
            children.push(object.into_tag().target_id()?.detach());
        }
        Kind::Blob => {}
    }

    Ok(())
}

/// The objects a fetch with these wants and common haves needs to transfer: everything reachable
/// from the wants that the client doesn't already have through its common commits. With
/// `include_tag`, annotated tags pointing into the sent set travel with it.
pub fn objects_to_send(
    repo: &gix::Repository,
    wants: &[ObjectId],
    haves: &[ObjectId],
    include_tag: bool,
) -> Result<Vec<ObjectId>, GitError> {
    let present = reachable(repo, haves)?;
    let mut objects = reachable_missing(repo, wants, &present)?;

    if include_tag {
        let sent: HashSet<ObjectId> = objects.iter().copied().collect();
        let mut extra = Vec::new();
        for tag in engine::tags(repo)? {
            let mut chain = Vec::new();
            let mut current = tag.target;
            loop {
                let object = match repo.try_find_object(current)? {
                    Some(object) => object,
                    None => break,
                };
                if object.kind != Kind::Tag {
                    break;
                }
                chain.push(current);
                current = object.into_tag().target_id()?.detach();
            }
            if sent.contains(&current) {
                for id in chain {
                    if !sent.contains(&id) && !extra.contains(&id) {
                        extra.push(id);
                    }
                }
            }
        }
        objects.extend(extra);
    }

    Ok(objects)
}

/// Writes a pack containing exactly `ids`. Existing pack entries are copied (deltas included)
/// when possible; loose objects are compressed into base entries.
pub fn build_pack(repo: &gix::Repository, ids: Vec<ObjectId>) -> Result<Vec<u8>, GitError> {
    use gix_pack::data::output::{count, entry};

    let should_interrupt = AtomicBool::new(false);
    // Copying existing pack entries needs a handle that pins the loaded packs: the object
    // database would otherwise be allowed to unmap a pack while its entries are being copied.
    let mut db = (*repo.objects).clone().into_inner();
    db.prevent_pack_unload();
    let (counts, _outcome) = count::objects(
        db.clone(),
        Box::new(ids.into_iter().map(Ok)),
        &gix::progress::Discard,
        &should_interrupt,
        count::objects::Options {
            thread_limit: Some(1),
            chunk_size: 10,
            input_object_expansion: count::objects::ObjectExpansion::AsIs,
        },
    )?;

    let num_entries = counts.len() as u32;
    let chunks = entry::iter_from_counts(
        counts,
        db,
        Box::new(gix::progress::Discard),
        entry::iter_from_counts::Options {
            thread_limit: Some(1),
            chunk_size: 10,
            version: Version::V2,
            ..Default::default()
        },
    )?;
    let ordered = gix::parallel::InOrderIter::from(chunks);

    let mut pack = Vec::new();
    let mut writer = gix_pack::data::output::bytes::FromEntriesIter::new(
        ordered,
        &mut pack,
        num_entries,
        Version::V2,
        repo.object_hash(),
    );
    for written in writer.by_ref() {
        written?;
    }

    Ok(pack)
}
