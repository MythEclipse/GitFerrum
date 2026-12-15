use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Repository, Visibility};

#[derive(Serialize)]
struct RepositoryCard {
    owner: String,
    name: String,
    full_name: String,
    description: Option<String>,
    visibility: Visibility,
    updated_at: Timestamp,
}

pub async fn show() -> laravel::Result<Page> {
    let repositories = Repository::query()
        .filter(Repository::visibility.eq(Visibility::Public))
        .with(Repository::owner)
        .order_by(Repository::updated_at.desc())
        .order_by(Repository::id.desc())
        .limit(12)
        .get()
        .await?;

    let cards: Vec<RepositoryCard> = repositories
        .into_iter()
        .filter_map(|repository| {
            let owner = repository.owner.try_loaded()?.username.clone();
            Some(RepositoryCard {
                full_name: format!("{owner}/{}", repository.name),
                owner,
                name: repository.name,
                description: repository.description,
                visibility: repository.visibility,
                updated_at: repository.updated_at,
            })
        })
        .collect();

    Ok(inertia::render(
        "Welcome",
        props! { laravelVersion => laravel::VERSION, repositories => cards },
    ))
}
