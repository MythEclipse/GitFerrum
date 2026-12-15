use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Issue, Repository};

/// A marker issues can be grouped under; closing it only closes the milestone, not its issues.
#[model]
pub struct Milestone {
    pub id: u64,
    pub repository_id: u64,
    pub title: String,
    pub description: Option<String>,
    pub due_on: Option<Date>,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[has_many]
    pub issues: HasMany<Issue>,
}

impl Milestone {
    pub fn is_closed(&self) -> bool {
        self.closed_at.is_some()
    }
}

#[factory(Milestone)]
pub struct MilestoneFactory;

impl MilestoneFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Milestone> {
        create!(Milestone {
            repository: Repository::factory(),
            title: fake.sentence(),
            description: None,
            due_on: None,
            closed_at: None,
        })
    }
}
