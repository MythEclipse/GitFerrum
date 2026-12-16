use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Repository;
use crate::support::glob;

/// Rules for a branch (or a `*` glob over branch names): how many approvals a pull request
/// into it needs, whether only administrators may push to it, and whether it may be deleted.
#[model]
pub struct BranchProtection {
    pub id: u64,
    pub repository_id: u64,
    pub pattern: String,
    pub required_approvals: u32,
    pub restrict_pushes: bool,
    pub allow_deletions: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}

impl BranchProtection {
    /// Whether this rule covers the given branch name (without `refs/heads/`).
    pub fn applies(&self, branch: &str) -> bool {
        glob::matches(&self.pattern, branch)
    }

    /// Patterns are branch names with optional `*` wildcards: letters, digits, `.`, `-`, `_`,
    /// `/`, and `*`.
    pub fn valid_pattern(pattern: &str) -> bool {
        !pattern.is_empty()
            && pattern.len() <= 100
            && !pattern.starts_with('/')
            && !pattern.ends_with('/')
            && !pattern.contains("..")
            && pattern
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "._-/*".contains(character))
    }
}

#[factory(BranchProtection)]
pub struct BranchProtectionFactory;

impl BranchProtectionFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<BranchProtection> {
        create!(BranchProtection {
            repository: Repository::factory(),
            pattern: "main",
            required_approvals: 1,
            restrict_pushes: false,
            allow_deletions: false,
        })
    }
}
