use laravel::model::{create, update};
use serde::Serialize;

use crate::models::{BranchProtection, BranchProtectionCheck, CommitState, CommitStatus};

/// One reported status as shown to users and the API.
#[derive(Serialize, Clone)]
pub struct StatusRow {
    pub context: String,
    pub state: CommitState,
    pub state_label: &'static str,
    pub description: Option<String>,
    pub target_url: Option<String>,
}

/// The combined state of a commit and the individual contexts behind it.
#[derive(Serialize, Clone)]
pub struct CombinedStatus {
    pub state: CommitState,
    pub state_label: &'static str,
    pub statuses: Vec<StatusRow>,
}

/// Reads every status of `sha` in a repository and folds them into one state: any failure or
/// error makes it a failure, any pending context keeps it pending, and an empty set is pending.
pub async fn combined(repository_id: &u64, sha: &str) -> laravel::Result<CombinedStatus> {
    let rows = CommitStatus::query()
        .filter(CommitStatus::repository_id.eq(repository_id) & CommitStatus::sha.eq(sha))
        .order_by(CommitStatus::context)
        .get()
        .await?;
    let state = if rows.is_empty() {
        CommitState::Pending
    } else if rows
        .iter()
        .any(|row| matches!(row.state, CommitState::Failure | CommitState::Error))
    {
        CommitState::Failure
    } else if rows.iter().all(|row| row.state.is_success()) {
        CommitState::Success
    } else {
        CommitState::Pending
    };
    let statuses: Vec<StatusRow> = rows
        .iter()
        .map(|row| StatusRow {
            context: row.context.clone(),
            state: row.state,
            state_label: row.state.label(),
            description: row.description.clone(),
            target_url: row.target_url.clone(),
        })
        .collect();

    Ok(CombinedStatus {
        state,
        state_label: state.label(),
        statuses,
    })
}

/// Records a status for one context of a commit, replacing the previous report for that context.
pub async fn record(
    repository_id: &u64,
    sha: &str,
    context: &str,
    state: CommitState,
    description: Option<&str>,
    target_url: Option<&str>,
    creator_id: Option<u64>,
) -> laravel::Result<()> {
    let existing = CommitStatus::query()
        .filter(
            CommitStatus::repository_id.eq(repository_id)
                & CommitStatus::sha.eq(sha)
                & CommitStatus::context.eq(context),
        )
        .first()
        .await?;
    match existing {
        Some(mut row) => {
            update!(row {
                state: state,
                description: description.map(str::to_owned),
                target_url: target_url.map(str::to_owned),
                creator_id: creator_id,
            })
            .await?
        }
        None => {
            create!(CommitStatus {
                repository_id: repository_id,
                sha: sha,
                context: context,
                state: state,
                description: description.map(str::to_owned),
                target_url: target_url.map(str::to_owned),
                creator_id: creator_id,
            })
            .await?;
        }
    }

    Ok(())
}

/// The required status check contexts of every protection rule that covers `branch`.
pub async fn required_checks(repository_id: &u64, branch: &str) -> laravel::Result<Vec<String>> {
    let protections = BranchProtection::query()
        .filter(BranchProtection::repository_id.eq(repository_id))
        .get()
        .await?;
    let mut contexts: Vec<String> = Vec::new();
    for protection in protections.iter().filter(|rule| rule.applies(branch)) {
        for check in BranchProtectionCheck::query()
            .filter(BranchProtectionCheck::branch_protection_id.eq(protection.id))
            .order_by(BranchProtectionCheck::id)
            .get()
            .await?
        {
            if !contexts.contains(&check.context) {
                contexts.push(check.context);
            }
        }
    }

    Ok(contexts)
}

/// Required contexts whose status on `sha` is missing or not successful.
pub async fn failing_required_checks(repository_id: &u64, branch: &str, sha: &str) -> laravel::Result<Vec<String>> {
    let required = required_checks(repository_id, branch).await?;
    if required.is_empty() {
        return Ok(Vec::new());
    }
    let statuses = combined(repository_id, sha).await?;
    let mut failing = Vec::new();
    for context in required {
        let passed = statuses
            .statuses
            .iter()
            .any(|row| row.context == context && row.state.is_success());
        if !passed {
            failing.push(context);
        }
    }

    Ok(failing)
}

/// The required check contexts stored for one protection rule.
pub async fn checks_for_protection(protection_id: &u64) -> laravel::Result<Vec<String>> {
    Ok(BranchProtectionCheck::query()
        .filter(BranchProtectionCheck::branch_protection_id.eq(protection_id))
        .order_by(BranchProtectionCheck::id)
        .get()
        .await?
        .into_iter()
        .map(|check| check.context)
        .collect())
}

/// The contexts a branch protection rule requires, replacing whatever was stored before.
pub async fn replace_required_checks(protection_id: &u64, contexts: &[String]) -> laravel::Result<()> {
    for existing in BranchProtectionCheck::query()
        .filter(BranchProtectionCheck::branch_protection_id.eq(protection_id))
        .get()
        .await?
    {
        existing.delete().await?;
    }
    for context in contexts {
        create!(BranchProtectionCheck {
            branch_protection_id: protection_id,
            context: context.as_str(),
        })
        .await?;
    }

    Ok(())
}

/// Parses the comma separated list of required checks from a form: trimmed entries, no
/// duplicates, at most 20 contexts of up to 100 characters.
pub fn parse_required_checks(raw: Option<&str>) -> laravel::Result<Vec<String>> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    let mut contexts: Vec<String> = Vec::new();
    for part in raw.split(',') {
        let context = part.trim();
        if context.is_empty() {
            continue;
        }
        if context.chars().count() > 100 {
            laravel::validation::invalid!(required_checks => "Each required status check can be at most 100 characters.");
        }
        if !contexts.iter().any(|existing| existing == context) {
            contexts.push(context.to_owned());
        }
    }
    if contexts.len() > 20 {
        laravel::validation::invalid!(required_checks => "Use at most 20 required status checks.");
    }

    Ok(contexts)
}
