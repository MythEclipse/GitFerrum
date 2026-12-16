use std::path::Path;

use serde::Serialize;

use super::browse::{self, Lookup};
use super::engine;
use super::error::GitError;

/// Where a repository keeps its workflow definitions.
pub const WORKFLOW_DIR: &str = ".gitferrum/workflows";

/// A workflow definition read from `.gitferrum/workflows/<stem>.json` on the default branch.
/// The file is a JSON object `{ "name": "CI", "jobs": ["build", "test"] }`; `name` defaults to
/// the file stem and jobs are listed in order.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WorkflowDefinition {
    pub path: String,
    pub name: String,
    pub jobs: Vec<String>,
    /// Events that start this workflow: `manual`, `push` and/or `schedule`; defaults to `manual`.
    pub events: Vec<String>,
    /// Five-field cron expression (UTC) for `schedule`, when present and valid.
    pub schedule: Option<String>,
}

/// Reads every JSON workflow definition from the default branch. A missing repository, branch
/// or directory yields an empty list; malformed files are skipped.
pub fn definitions(
    root: &Path,
    owner_id: u64,
    repository_id: u64,
    default_branch: &str,
) -> Result<Vec<WorkflowDefinition>, GitError> {
    let repo = engine::open(root, owner_id, repository_id)?;
    let Some(commit) = engine::resolve_commit(&repo, &format!("refs/heads/{default_branch}"))? else {
        return Ok(Vec::new());
    };
    let Lookup::Directory(directory) = browse::lookup(&repo, commit, WORKFLOW_DIR)? else {
        return Ok(Vec::new());
    };
    let mut definitions = Vec::new();
    for entry in directory.entries {
        if entry.kind != "file" || !entry.name.ends_with(".json") {
            continue;
        }
        let stem = entry.name.trim_end_matches(".json");
        let Some((_, bytes)) = browse::read_raw(&repo, commit, &entry.path)? else {
            continue;
        };
        if let Some(definition) = parse(stem, &format!("{WORKFLOW_DIR}/{stem}.json"), &bytes) {
            definitions.push(definition);
        }
    }
    definitions.sort_by_key(|definition| definition.name.to_lowercase());

    Ok(definitions)
}

fn parse(stem: &str, path: &str, bytes: &[u8]) -> Option<WorkflowDefinition> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let name = value
        .get("name")
        .and_then(|name| name.as_str())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(stem);
    if !valid_name(name) {
        return None;
    }
    let mut jobs: Vec<String> = Vec::new();
    for job in value.get("jobs")?.as_array()? {
        let Some(job) = job.as_str() else {
            continue;
        };
        let job = job.trim();
        if !valid_name(job) || jobs.iter().any(|existing| existing == job) {
            continue;
        }
        jobs.push(job.to_owned());
    }
    if jobs.is_empty() || jobs.len() > 20 {
        return None;
    }
    let schedule = value
        .get("schedule")
        .and_then(|schedule| schedule.as_str())
        .map(str::trim)
        .filter(|schedule| crate::cron::valid(schedule))
        .map(str::to_owned);
    let mut events: Vec<String> = Vec::new();
    match value.get("on") {
        Some(serde_json::Value::String(event)) => events.push(event.clone()),
        Some(serde_json::Value::Array(list)) => {
            for event in list {
                if let Some(event) = event.as_str() {
                    events.push(event.to_owned());
                }
            }
        }
        _ => {}
    }
    events.retain(|event| matches!(event.as_str(), "manual" | "push" | "schedule"));
    if schedule.is_none() {
        events.retain(|event| event != "schedule");
    }
    events.sort();
    events.dedup();
    if events.is_empty() {
        events.push("manual".to_owned());
    }

    Some(WorkflowDefinition {
        path: path.to_owned(),
        name: name.to_owned(),
        jobs,
        events,
        schedule,
    })
}

/// Workflow and job names: letters, digits, `.`, `_`, `-` and spaces, at most 80 characters.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | ' '))
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn a_definition_reads_its_name_and_jobs() {
        let definition = parse(
            "ci",
            ".gitferrum/workflows/ci.json",
            br#"{"name": "CI", "jobs": ["build", "test", "build"], "on": ["push", "manual", "other"]}"#,
        )
        .expect("a valid definition");
        assert_eq!(definition.name, "CI");
        assert_eq!(definition.jobs, vec!["build", "test"]);
        assert_eq!(definition.events, vec!["manual", "push"]);
        assert_eq!(definition.schedule, None);
    }

    #[test]
    fn the_file_stem_names_unnamed_definitions_and_bad_files_are_skipped() {
        let definition = parse("release", "release.json", br#"{"jobs": ["publish"]}"#).expect("valid");
        assert_eq!(definition.name, "release");
        assert_eq!(definition.events, vec!["manual"]);
        assert!(parse("empty", "empty.json", br#"{"jobs": []}"#).is_none());
        assert!(parse("bad", "bad.json", br#"{"jobs": ["a/b"]}"#).is_none());
        assert!(parse("broken", "broken.json", b"not json").is_none());
    }
}
