use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::git::{blocking, engine, storage};
use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::{NotificationKind, Release, Repository, User};
use crate::notifications;
use crate::support::markdown;
use crate::webhooks;

#[derive(Serialize)]
pub struct ReleaseRow {
    pub id: u64,
    pub tag_name: String,
    pub name: String,
    pub prerelease: bool,
    pub draft: bool,
    pub author: Profile,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
pub struct ReleaseView {
    pub id: u64,
    pub tag_name: String,
    pub name: String,
    pub body_html: Option<String>,
    pub prerelease: bool,
    pub draft: bool,
    pub author: Profile,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReleaseInput {
    #[validate(required, max_length(255))]
    pub tag_name: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
}

pub async fn index(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let in_repository = Release::repository_id.eq(view.repository.id);
    let condition = if view.can_write() {
        in_repository
    } else {
        let published = false;
        in_repository & Release::draft.eq(published)
    };
    let rows: Vec<ReleaseRow> = Release::query()
        .filter(condition)
        .with(Release::author)
        .order_by(Release::created_at.desc())
        .order_by(Release::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|release| ReleaseRow {
            id: release.id,
            tag_name: release.tag_name,
            name: release.name,
            prerelease: release.prerelease,
            draft: release.draft,
            author: Profile::from(release.author.try_loaded().expect("releases load their author")),
            published_at: release.published_at,
            created_at: release.created_at,
        })
        .collect();

    Ok(inertia::render(
        "Repositories/Releases",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            releases => rows,
            can_write => view.can_write(),
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn create(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_can_write(&view)?;
    let tags = tag_names(&view.repository).await?;

    Ok(inertia::render(
        "Repositories/ReleaseNew",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            tags,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<ReleaseInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let tag = checked_tag(&view.repository, &form.tag_name).await?;
    ensure_unique(&view.repository.id, &tag, None).await?;

    let published_at: Option<Timestamp> = (!form.draft).then(|| laravel::now().into());
    let release = create!(Release {
        repository: &view.repository,
        tag_name: &tag,
        name: &form.name,
        body: form.body.clone(),
        author: view.signed_in(),
        prerelease: form.prerelease,
        draft: form.draft,
        published_at: published_at,
    })
    .await?;
    if !form.draft {
        webhooks::dispatch(
            &view.repository,
            view.signed_in(),
            "release_published",
            serde_json::json!({
                "release": {
                    "id": release.id,
                    "tag_name": release.tag_name,
                    "name": release.name,
                },
            }),
        )
        .await?;
        announce(&view, &release).await?;
    }

    Ok(redirect!(
        show,
        view.owner.username(),
        &view.repository.name,
        release.id
    ))
}

pub async fn show(
    auth: Auth<User>,
    Params((username, name, release)): Params<(String, String, u64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let release = find_release(&view.repository, release).await?;
    if !release.visible_to(view.can_write()) {
        laravel::abort!(404);
    }
    let release = Release::query()
        .filter(Release::id.eq(release.id))
        .with(Release::author)
        .first()
        .await?
        .expect("the release was just found");
    let can_write = view.can_write();
    let signed_in = view.user.as_ref();

    Ok(inertia::render(
        "Repositories/ReleaseShow",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            release => ReleaseView {
                id: release.id,
                tag_name: release.tag_name.clone(),
                name: release.name.clone(),
                body_html: release.body.as_deref().map(markdown::render),
                prerelease: release.prerelease,
                draft: release.draft,
                author: Profile::from(
                    release.author.try_loaded().expect("releases load their author"),
                ),
                published_at: release.published_at,
                created_at: release.created_at,
            },
            can_edit => signed_in.is_some_and(|user| release.can_edit(user, can_write)),
            can_admin => view.can_administer(),
        },
    ))
}

pub async fn edit(
    auth: Auth<User>,
    Params((username, name, release)): Params<(String, String, u64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let release = find_release(&view.repository, release).await?;
    ensure_can_edit(&view, &release)?;
    let tags = tag_names(&view.repository).await?;

    Ok(inertia::render(
        "Repositories/ReleaseEdit",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            release => ReleaseFields::from(&release),
            tags,
        },
    ))
}

#[derive(Serialize)]
pub struct ReleaseFields {
    pub id: u64,
    pub tag_name: String,
    pub name: String,
    pub body: Option<String>,
    pub prerelease: bool,
    pub draft: bool,
}

impl From<&Release> for ReleaseFields {
    fn from(release: &Release) -> Self {
        Self {
            id: release.id,
            tag_name: release.tag_name.clone(),
            name: release.name.clone(),
            body: release.body.clone(),
            prerelease: release.prerelease,
            draft: release.draft,
        }
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, release)): Params<(String, String, u64)>,
    Valid(form): Valid<ReleaseInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    let mut row = find_release(&view.repository, release).await?;
    ensure_can_edit(&view, &row)?;
    let tag = checked_tag(&view.repository, &form.tag_name).await?;
    ensure_unique(&view.repository.id, &tag, Some(row.id)).await?;

    let published_at: Option<Timestamp> = if form.draft {
        None
    } else {
        Some(row.published_at.unwrap_or_else(|| laravel::now().into()))
    };
    let was_draft = row.draft;
    update!(row {
        tag_name: tag.clone(),
        name: form.name.clone(),
        body: form.body.clone(),
        prerelease: form.prerelease,
        draft: form.draft,
        published_at: published_at,
    })
    .await?;
    if was_draft && !form.draft {
        webhooks::dispatch(
            &view.repository,
            view.signed_in(),
            "release_published",
            serde_json::json!({
                "release": {
                    "id": row.id,
                    "tag_name": row.tag_name,
                    "name": row.name,
                },
            }),
        )
        .await?;
        announce(&view, &row).await?;
    }

    Ok(redirect!(show, view.owner.username(), &view.repository.name, row.id))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, release)): Params<(String, String, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if !view.can_administer() {
        laravel::abort!(403);
    }
    let release = find_release(&view.repository, release).await?;
    release.delete().await?;

    Ok(redirect!(index, view.owner.username(), &view.repository.name))
}

/// Notifies the repository's watchers (and owners) that `release` was published.
async fn announce(view: &Access, release: &Release) -> laravel::Result<()> {
    let url = notifications::path(&view.owner, &view.repository, "releases", release.id as i64);
    let recipients = notifications::owners(&view.owner).await?;
    notifications::send(
        &view.repository,
        view.signed_in(),
        recipients,
        NotificationKind::ReleasePublished,
        &release.name,
        &url,
    )
    .await?;

    Ok(())
}

fn ensure_can_write(view: &Access) -> laravel::Result<()> {
    if !view.can_write() {
        laravel::abort!(403);
    }

    Ok(())
}

fn ensure_can_edit(view: &Access, release: &Release) -> laravel::Result<()> {
    if !release.can_edit(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }

    Ok(())
}

async fn find_release(repository: &Repository, id: u64) -> laravel::Result<Release> {
    let Some(release) = Release::first_where(Release::id.eq(id) & Release::repository_id.eq(repository.id)).await?
    else {
        laravel::abort!(404);
    };

    Ok(release)
}

/// The tag must exist in the repository's Git data.
async fn checked_tag(repository: &Repository, tag_name: &str) -> laravel::Result<String> {
    let tag = tag_name.trim().to_owned();
    let owner_id = repository.owner_id;
    let repository_id = repository.id;
    let wanted = tag.clone();
    let exists = blocking(move || {
        let root = storage::root();
        let repo = engine::open(&root, owner_id, repository_id)?;
        let found = engine::tags(&repo)?.iter().any(|reference| {
            reference
                .name
                .strip_prefix("refs/tags/")
                .is_some_and(|name| name == wanted)
        });

        Ok(found)
    })
    .await?;
    if !exists {
        invalid!(tag_name => "Pick a tag that exists in this repository.");
    }

    Ok(tag)
}

async fn ensure_unique(repository_id: &u64, tag_name: &str, except: Option<u64>) -> laravel::Result<()> {
    let base = Release::repository_id.eq(repository_id) & Release::tag_name.eq(tag_name);
    let condition = match except {
        Some(except) => base & Release::id.ne(except),
        None => base,
    };
    if Release::query().filter(condition).exists().await? {
        invalid!(tag_name => "This tag already has a release.");
    }

    Ok(())
}

async fn tag_names(repository: &Repository) -> laravel::Result<Vec<String>> {
    let owner_id = repository.owner_id;
    let repository_id = repository.id;
    let mut names = blocking(move || {
        let root = storage::root();
        let repo = engine::open(&root, owner_id, repository_id)?;
        let names: Vec<String> = engine::tags(&repo)?
            .into_iter()
            .filter_map(|reference| reference.name.strip_prefix("refs/tags/").map(str::to_owned))
            .collect();

        Ok(names)
    })
    .await?;
    names.sort();

    Ok(names)
}
