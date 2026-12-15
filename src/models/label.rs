use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// A coloured label attached to a repository's issues.
#[model]
pub struct Label {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub color: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}

impl Label {
    /// Accepts `#RRGGBB` or `RRGGBB` and returns the six lowercase hex digits stored in the
    /// database, or `None` when the value isn't a hex colour.
    pub fn normalize_color(input: &str) -> Option<String> {
        let hex = input.trim().trim_start_matches('#');
        let valid = hex.len() == 6 && hex.chars().all(|character| character.is_ascii_hexdigit());

        valid.then(|| hex.to_ascii_lowercase())
    }
}

#[factory(Label)]
pub struct LabelFactory;

impl LabelFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Label> {
        create!(Label {
            repository: Repository::factory(),
            name: fake.unique().word(),
            color: "ededed",
            description: None,
        })
    }
}
