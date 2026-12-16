use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::audit;
use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::{User, WikiPage};
use crate::support::references::References;

const SLUG_MAX: usize = 80;

#[laravel::input]
#[validate(authenticated)]
pub struct WikiPageInput {
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
}

#[derive(Serialize)]
pub struct WikiPageRow {
    pub slug: String,
    pub title: String,
    pub author: Profile,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct WikiPageView {
    pub slug: String,
    pub title: String,
    pub body: String,
    pub body_html: String,
    pub author: Profile,
    pub updated_at: Timestamp,
}

/// `GET /{owner}/{repo}/wiki`: every page of the wiki, sorted by title.
pub async fn index(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let pages: Vec<WikiPageRow> = WikiPage::query()
        .filter(WikiPage::repository_id.eq(view.repository.id))
        .with(WikiPage::author)
        .order_by(WikiPage::title)
        .get()
        .await?
        .iter()
        .map(|page| WikiPageRow {
            slug: page.slug.clone(),
            title: page.title.clone(),
            author: Profile::from(page.author.try_loaded().expect("wiki pages load their author")),
            updated_at: page.updated_at,
        })
        .collect();

    Ok(inertia::render(
        "Repositories/WikiIndex",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            pages,
            can_write => view.can_write() && !view.repository.is_archived(),
            can_admin => view.can_administer(),
        },
    ))
}

/// `GET /{owner}/{repo}/wiki/{slug}`: renders one page with mention and reference links.
pub async fn show(
    auth: Auth<User>,
    Params((username, name, slug)): Params<(String, String, String)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let page = find_page(&view.repository.id, &slug).await?;
    let body = page.body.clone().unwrap_or_default();
    let references = References::build(&view.owner, &view.repository, &[body.as_str()]).await?;
    let page_view = WikiPageView {
        slug: page.slug.clone(),
        title: page.title.clone(),
        body_html: references.render(&body),
        body,
        author: Profile::from(page.author.try_loaded().expect("wiki pages load their author")),
        updated_at: page.updated_at,
    };

    Ok(inertia::render(
        "Repositories/WikiShow",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            page => page_view,
            can_write => view.can_write() && !view.repository.is_archived(),
            can_admin => view.can_administer(),
        },
    ))
}

/// `GET /{owner}/{repo}/wiki/new`: the editor for a new page.
pub async fn create(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_can_write(&view)?;

    Ok(inertia::render(
        "Repositories/WikiForm",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            page => Option::<WikiPageView>::None,
            can_admin => view.can_administer(),
        },
    ))
}

/// `GET /{owner}/{repo}/wiki/{slug}/edit`: the editor for an existing page.
pub async fn edit(
    auth: Auth<User>,
    Params((username, name, slug)): Params<(String, String, String)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_can_write(&view)?;
    let page = find_page(&view.repository.id, &slug).await?;
    let page_view = WikiPageView {
        slug: page.slug.clone(),
        title: page.title.clone(),
        body: page.body.clone().unwrap_or_default(),
        body_html: String::new(),
        author: Profile::from(page.author.try_loaded().expect("wiki pages load their author")),
        updated_at: page.updated_at,
    };

    Ok(inertia::render(
        "Repositories/WikiForm",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            page => page_view,
            can_admin => view.can_administer(),
        },
    ))
}

/// `POST /{owner}/{repo}/wiki`: creates a page, deriving its slug from the title.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<WikiPageInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let title = form.title.trim().to_owned();
    let slug = slugify(&title)?;
    ensure_unique_slug(&view.repository.id, &slug, None).await?;

    let body = form
        .body
        .as_deref()
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .map(str::to_owned);
    let page = create!(WikiPage {
        repository: &view.repository,
        slug: slug.as_str(),
        title: title.as_str(),
        body,
        author: view.signed_in(),
    })
    .await?;

    Ok(redirect!(show, view.owner.username(), &view.repository.name, &page.slug).with("status", "Wiki page created."))
}

/// `PATCH /{owner}/{repo}/wiki/{slug}`: updates the title (and with it the slug) and the body.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, slug)): Params<(String, String, String)>,
    Valid(form): Valid<WikiPageInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let mut page = find_page(&view.repository.id, &slug).await?;
    let title = form.title.trim().to_owned();
    let new_slug = slugify(&title)?;
    ensure_unique_slug(&view.repository.id, &new_slug, Some(page.id)).await?;
    let body = form
        .body
        .as_deref()
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .map(str::to_owned);

    update!(page {
        slug: new_slug.as_str(),
        title: title.as_str(),
        body,
    })
    .await?;

    Ok(redirect!(show, view.owner.username(), &view.repository.name, &new_slug).with("status", "Wiki page updated."))
}

/// `DELETE /{owner}/{repo}/wiki/{slug}`: removes a page from the wiki.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, slug)): Params<(String, String, String)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_can_write(&view)?;
    let page = find_page(&view.repository.id, &slug).await?;
    let title = page.title.clone();
    page.delete().await?;
    audit::record(
        view.signed_in(),
        "wiki.page_deleted",
        format!(
            "Deleted wiki page \"{title}\" from {}/{}",
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(redirect!(index, view.owner.username(), &view.repository.name).with("status", "Wiki page deleted."))
}

/// Turns a page title into a URL slug: lowercase letters, digits and single hyphens.
fn slugify(title: &str) -> laravel::Result<String> {
    let mut slug = String::new();
    for ch in title.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-').to_owned();
    if slug.is_empty() {
        invalid!(title => "The title needs at least one letter or digit.");
    }
    if slug.len() > SLUG_MAX {
        let cut = slug[..SLUG_MAX].trim_end_matches('-').to_owned();
        return Ok(cut);
    }

    Ok(slug)
}

async fn ensure_unique_slug(repository_id: &u64, slug: &str, ignore: Option<u64>) -> laravel::Result<()> {
    let existing = WikiPage::first_where(WikiPage::repository_id.eq(repository_id) & WikiPage::slug.eq(slug)).await?;
    if existing.is_some_and(|page| Some(page.id) != ignore) {
        invalid!(title => "A wiki page with that title already exists.");
    }

    Ok(())
}

async fn find_page(repository_id: &u64, slug: &str) -> laravel::Result<WikiPage> {
    let Some(page) = WikiPage::query()
        .filter(WikiPage::repository_id.eq(repository_id) & WikiPage::slug.eq(slug))
        .with(WikiPage::author)
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    Ok(page)
}

fn ensure_can_write(view: &Access) -> laravel::Result<()> {
    if !view.can_write() {
        laravel::abort!(403);
    }
    if view.repository.is_archived() {
        laravel::abort!(403);
    }

    Ok(())
}
