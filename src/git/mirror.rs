use std::collections::BTreeSet;
use std::path::Path;

use gix::bstr::BString;
use gix::refs::transaction::{PreviousValue, RefEdit};
use gix::refs::{FullName, Target};

use crate::git::engine;
use crate::git::error::GitError;

/// What one mirror sync changed in the target repository.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MirrorReport {
    pub refs_updated: usize,
    pub refs_deleted: usize,
    pub objects_copied: usize,
}

/// Pulls every branch and tag of the bare repository at `source_path` into `target`: object
/// files (loose and packs) missing from the target are copied first, then refs under
/// `refs/heads/` and `refs/tags/` are pointed at the source ids and target refs that no longer
/// exist in the source are deleted. The target's `HEAD` is left alone unless the current default
/// branch disappeared, in which case it points at the first source branch when there is one.
pub fn sync(source_path: &Path, target: &gix::Repository) -> Result<MirrorReport, GitError> {
    let source = gix::open(source_path)?;
    if !source.is_bare() {
        return Err(GitError::invalid("mirror source is not a bare repository"));
    }
    let mut report = MirrorReport {
        objects_copied: copy_objects(source.path(), target.path())?,
        ..MirrorReport::default()
    };

    let mut wanted = BTreeSet::new();
    let mut refs = engine::branches(&source)?;
    refs.extend(engine::tags(&source)?);
    for reference in &refs {
        let name = FullName::try_from(reference.name.as_str()).map_err(|_| GitError::invalid("invalid ref name"))?;
        target.edit_reference(RefEdit::update(
            name,
            Target::Object(reference.target),
            PreviousValue::Any,
            BString::from("mirror sync"),
        ))?;
        wanted.insert(reference.name.clone());
        report.refs_updated += 1;
    }

    let mut existing = engine::branches(target)?;
    existing.extend(engine::tags(target)?);
    for reference in existing {
        if wanted.contains(&reference.name) {
            continue;
        }
        let name = FullName::try_from(reference.name.as_str()).map_err(|_| GitError::invalid("invalid ref name"))?;
        target.edit_reference(RefEdit::delete(name, PreviousValue::Any))?;
        report.refs_deleted += 1;
    }

    let head_ok = target
        .head()
        .ok()
        .and_then(|head| head.referent_name().map(|name| name.as_bstr().to_string()))
        .is_some_and(|name| wanted.contains(&name));
    if !head_ok && let Some(first) = refs.iter().find(|reference| reference.name.starts_with("refs/heads/")) {
        let branch = first.name.trim_start_matches("refs/heads/");
        engine::set_head(target, branch)?;
    }

    Ok(report)
}

/// Copies loose object files and pack files that the target does not already have. Existing
/// target files with the same name are the same content-addressed (or pack-indexed) content and
/// are left untouched.
fn copy_objects(source: &Path, target: &Path) -> Result<usize, GitError> {
    let source_objects = source.join("objects");
    let target_objects = target.join("objects");
    let mut copied = 0;
    for entry in std::fs::read_dir(&source_objects)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy().to_string();
        if name == "info" {
            continue;
        }
        if name == "pack" {
            let destination = target_objects.join("pack");
            std::fs::create_dir_all(&destination)?;
            for file in std::fs::read_dir(entry.path())? {
                let file = file?;
                if !file.file_type()?.is_file() {
                    continue;
                }
                let destination = destination.join(file.file_name());
                if !destination.exists() {
                    std::fs::copy(file.path(), destination)?;
                    copied += 1;
                }
            }
            continue;
        }
        if name.len() != 2 || !entry.file_type()?.is_dir() {
            continue;
        }
        let destination = target_objects.join(&name);
        std::fs::create_dir_all(&destination)?;
        for file in std::fs::read_dir(entry.path())? {
            let file = file?;
            let destination = destination.join(file.file_name());
            if !destination.exists() {
                std::fs::copy(file.path(), destination)?;
                copied += 1;
            }
        }
    }

    Ok(copied)
}
