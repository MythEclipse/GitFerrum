use std::collections::HashMap;

use laravel::model::create;
use serde::Serialize;

use crate::models::{Reaction, User};

/// The reactions a user can leave, in display order.
pub const REACTIONS: [&str; 8] = ["+1", "-1", "laugh", "hooray", "confused", "heart", "rocket", "eyes"];

/// The kinds of things reactions can be attached to.
pub const TARGETS: [&str; 4] = ["issue", "issue_comment", "pull_request", "pull_request_comment"];

/// How one reaction looks to the viewer: its name, total count and whether the viewer reacted.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct ReactionChip {
    pub reaction: &'static str,
    pub count: u64,
    pub reacted: bool,
}

pub fn valid_reaction(name: &str) -> bool {
    REACTIONS.contains(&name)
}

pub fn valid_target(target: &str) -> bool {
    TARGETS.contains(&target)
}

/// Adds the user's reaction to a target, or removes it when it is already there. Returns
/// `true` when a reaction was added and `false` when one was removed.
pub async fn toggle(user: &User, target_type: &str, target_id: u64, reaction: &str) -> laravel::Result<bool> {
    let existing = Reaction::first_where(
        Reaction::user_id.eq(user.id)
            & Reaction::target_type.eq(target_type)
            & Reaction::target_id.eq(target_id)
            & Reaction::reaction.eq(reaction),
    )
    .await?;
    if let Some(row) = existing {
        row.delete().await?;
        return Ok(false);
    }
    create!(Reaction {
        user: user,
        target_type: target_type,
        target_id: target_id,
        reaction: reaction,
    })
    .await?;

    Ok(true)
}

/// Reaction chips grouped by target id for one target type, each in `REACTIONS` order. Targets
/// without reactions are absent from the map.
pub async fn chips(
    target_type: &str,
    target_ids: &[u64],
    viewer: Option<&User>,
) -> laravel::Result<HashMap<u64, Vec<ReactionChip>>> {
    if target_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<u64> = target_ids.to_vec();
    let rows = Reaction::query()
        .filter(Reaction::target_type.eq(target_type) & Reaction::target_id.is_in(&ids))
        .get()
        .await?;
    let mut grouped: HashMap<u64, HashMap<&'static str, (u64, bool)>> = HashMap::new();
    for row in rows {
        let Some(name) = REACTIONS.iter().find(|name| **name == row.reaction).copied() else {
            continue;
        };
        let entry = grouped
            .entry(row.target_id)
            .or_default()
            .entry(name)
            .or_insert((0, false));
        entry.0 += 1;
        if viewer.is_some_and(|user| user.id == row.user_id) {
            entry.1 = true;
        }
    }

    Ok(grouped
        .into_iter()
        .map(|(target_id, counts)| {
            let chips = REACTIONS
                .iter()
                .filter_map(|name| {
                    counts.get(name).map(|(count, reacted)| ReactionChip {
                        reaction: name,
                        count: *count,
                        reacted: *reacted,
                    })
                })
                .collect();
            (target_id, chips)
        })
        .collect())
}

/// The chips for one target, or an empty list when nothing is known about it.
pub fn chips_for(chips: &HashMap<u64, Vec<ReactionChip>>, target_id: u64) -> Vec<ReactionChip> {
    chips.get(&target_id).cloned().unwrap_or_default()
}
