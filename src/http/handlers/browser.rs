use laravel::auth::Auth;
use laravel::http::{Response, header};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::git::browse::{self, CommitInfo, Lookup};
use crate::git::{engine, storage};
use crate::http::handlers::profiles::Profile;
use crate::models::{Repository, RepositoryRole, User};

const PER_PAGE: usize = 25;

#[laravel::query]
pub struct PageQuery {
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

struct Access {
    repository: Repository,
    owner: User,
    role: Option<RepositoryRole>,
}

async fn access(auth: &Auth<User>, username: &str, name: &str) -> laravel::Result<Access> {
    let user = auth.user().await?;
    let (repository, owner) = Repository::find_visible(username, name, user.as_ref()).await?;
    let role = repository.role_for(user.as_ref()).await?;

    Ok(Access {
        repository,
        owner,
        role,
    })
}

impl Access {
    fn can_write(&self) -> bool {
        self.role.is_some_and(|role| role >= RepositoryRole::Write)
    }
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum TreeContent {
    Directory { directory: browse::Directory },
    File { file: browse::FileContent },
}

pub async fn tree_root(
    auth: Auth<User>,
    Params((username, name, reference)): Params<(String, String, String)>,
) -> laravel::Result<Page> {
    tree_page(auth, username, name, reference, String::new()).await
}

pub async fn tree(
    auth: Auth<User>,
    Params((username, name, reference, path)): Params<(String, String, String, String)>,
) -> laravel::Result<Page> {
    tree_page(auth, username, name, reference, path).await
}

async fn tree_page(
    auth: Auth<User>,
    username: String,
    name: String,
    reference: String,
    path: String,
) -> laravel::Result<Page> {
    let view = access(&auth, &username, &name).await?;
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let (reference_for_git, path_for_git) = (reference.clone(), path.clone());

    let data = crate::git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let Some(commit) = engine::resolve_commit(&repo, &reference_for_git)? else {
            return Ok(None);
        };
        let commit_info = browse::commit_info(&repo, commit)?;
        let branches = engine::branches(&repo)?;
        let content = match browse::lookup(&repo, commit, &path_for_git)? {
            Lookup::Missing => None,
            Lookup::Directory(directory) => Some(TreeContent::Directory { directory }),
            Lookup::File(file) => Some(TreeContent::File { file }),
        };

        Ok(Some((commit_info, branches, content)))
    })
    .await?;

    let Some((commit, branches, content)) = data else {
        laravel::abort!(404);
    };
    let Some(content) = content else {
        laravel::abort!(404);
    };
    let branches: Vec<String> = branches.into_iter().map(|branch| branch.short_name).collect();
    let can_write = view.can_write();
    let can_admin = view.role.is_some_and(|role| role >= RepositoryRole::Admin);

    Ok(inertia::render(
        "Repositories/Tree",
        props! {
            repository => view.repository,
            owner => Profile::from(&view.owner),
            reference,
            path,
            commit,
            branches,
            content,
            can_write,
            can_admin,
        },
    ))
}

/// Serves the file's bytes. Text is served as `text/plain`; everything else is an attachment,
/// so a committed HTML or SVG file can never run script on this origin.
pub async fn raw(
    auth: Auth<User>,
    Params((username, name, reference, path)): Params<(String, String, String, String)>,
) -> laravel::Result<Response> {
    let view = access(&auth, &username, &name).await?;
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);

    let data = crate::git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let Some(commit) = engine::resolve_commit(&repo, &reference)? else {
            return Ok(None);
        };

        browse::read_raw(&repo, commit, &path)
    })
    .await?;

    let Some((path, bytes)) = data else {
        laravel::abort!(404);
    };
    let file_name = path.rsplit('/').next().unwrap_or("file").to_owned();
    let binary = bytes.iter().take(8000).any(|byte| *byte == 0);

    let (content_type, disposition) = if binary {
        (
            "application/octet-stream",
            format!("attachment; filename=\"{file_name}\""),
        )
    } else {
        ("text/plain; charset=utf-8", "inline".to_owned())
    };

    let mut response = bytes.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, header::HeaderValue::from_static(content_type));
    headers.insert(
        header::CONTENT_DISPOSITION,
        header::HeaderValue::from_str(&disposition).unwrap_or_else(|_| header::HeaderValue::from_static("attachment")),
    );

    Ok(response)
}

pub async fn commit(
    auth: Auth<User>,
    Params((username, name, commit_id)): Params<(String, String, String)>,
) -> laravel::Result<Page> {
    let view = access(&auth, &username, &name).await?;
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);

    let data = crate::git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let Some(commit) = engine::resolve_commit(&repo, &commit_id)? else {
            return Ok(None);
        };
        let Some(commit_info) = browse::commit_info(&repo, commit)? else {
            return Ok(None);
        };
        let parent = commit_info
            .parents
            .first()
            .and_then(|parent| gix::hash::ObjectId::from_hex(parent.as_bytes()).ok());
        let changes = browse::diff_commits(&repo, parent, commit)?;

        Ok(Some((commit_info, changes)))
    })
    .await?;

    let Some((commit, changes)) = data else {
        laravel::abort!(404);
    };
    let can_admin = view.role.is_some_and(|role| role >= RepositoryRole::Admin);

    Ok(inertia::render(
        "Repositories/Commit",
        props! {
            repository => view.repository,
            owner => Profile::from(&view.owner),
            commit,
            changes,
            can_admin,
        },
    ))
}

pub async fn commits_root(
    auth: Auth<User>,
    Params((username, name, reference)): Params<(String, String, String)>,
    Query(query): Query<PageQuery>,
) -> laravel::Result<Page> {
    commits_page(auth, username, name, reference, None, query.page).await
}

pub async fn commits(
    auth: Auth<User>,
    Params((username, name, reference, path)): Params<(String, String, String, String)>,
    Query(query): Query<PageQuery>,
) -> laravel::Result<Page> {
    commits_page(auth, username, name, reference, Some(path), query.page).await
}

async fn commits_page(
    auth: Auth<User>,
    username: String,
    name: String,
    reference: String,
    path: Option<String>,
    page: u32,
) -> laravel::Result<Page> {
    let view = access(&auth, &username, &name).await?;
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let offset = (page as usize - 1) * PER_PAGE;
    let (reference_for_git, path_for_git) = (reference.clone(), path.clone());

    let data = crate::git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let Some(commit) = engine::resolve_commit(&repo, &reference_for_git)? else {
            return Ok(None);
        };

        match &path_for_git {
            None => {
                let (commits, has_more) = browse::history(&repo, commit, offset, PER_PAGE)?;
                Ok(Some((commits, has_more)))
            }
            Some(path) => {
                let (commits, has_more) = browse::file_history(&repo, commit, path, offset, PER_PAGE)?;
                Ok(Some((commits, has_more)))
            }
        }
    })
    .await?;

    let Some((commits, has_more)) = data else {
        laravel::abort!(404);
    };
    let can_admin = view.role.is_some_and(|role| role >= RepositoryRole::Admin);

    Ok(inertia::render(
        "Repositories/Commits",
        props! {
            repository => view.repository,
            owner => Profile::from(&view.owner),
            reference,
            path,
            commits,
            has_more,
            page,
            can_admin,
        },
    ))
}

#[derive(Serialize)]
pub struct BlamePayload {
    pub path: String,
    pub lines: Vec<browse::BlameLine>,
}

pub async fn blame(
    auth: Auth<User>,
    Params((username, name, reference, path)): Params<(String, String, String, String)>,
) -> laravel::Result<Page> {
    let view = access(&auth, &username, &name).await?;
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let (reference_for_git, path_for_git) = (reference.clone(), path.clone());

    let lines = crate::git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let Some(commit) = engine::resolve_commit(&repo, &reference_for_git)? else {
            return Ok(None);
        };

        browse::blame(&repo, commit, &path_for_git)
    })
    .await?;

    let Some(lines) = lines else {
        laravel::abort!(404);
    };
    let can_admin = view.role.is_some_and(|role| role >= RepositoryRole::Admin);

    Ok(inertia::render(
        "Repositories/Blame",
        props! {
            repository => view.repository,
            owner => Profile::from(&view.owner),
            reference,
            path,
            lines,
            can_admin,
        },
    ))
}

#[derive(Serialize)]
pub struct BranchRow {
    pub name: String,
    pub target: String,
    pub title: String,
    pub time: i64,
    pub is_default: bool,
}

pub async fn branches(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = access(&auth, &username, &name).await?;
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let default_branch = view.repository.default_branch.clone();

    let rows = crate::git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let mut rows = Vec::new();
        for branch in engine::branches(&repo)? {
            let info = browse::commit_info(&repo, branch.target)?;
            rows.push(BranchRow {
                is_default: branch.short_name == default_branch,
                name: branch.short_name,
                target: branch.target.to_string(),
                title: info.as_ref().map(|info| info.title.clone()).unwrap_or_default(),
                time: info.as_ref().map(|info| info.author.time).unwrap_or_default(),
            });
        }

        Ok(rows)
    })
    .await?;

    let can_admin = view.role.is_some_and(|role| role >= RepositoryRole::Admin);

    Ok(inertia::render(
        "Repositories/Branches",
        props! {
            repository => view.repository,
            owner => Profile::from(&view.owner),
            branches => rows,
            can_admin,
        },
    ))
}

#[derive(Serialize)]
pub struct TagRow {
    pub name: String,
    pub target: String,
    pub commit: Option<CommitInfo>,
}

pub async fn tags(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = access(&auth, &username, &name).await?;
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);

    let rows = crate::git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let mut rows = Vec::new();
        for tag in engine::tags(&repo)? {
            let commit = tag
                .peeled
                .or(Some(tag.target))
                .and_then(|id| browse::commit_info(&repo, id).ok().flatten());
            rows.push(TagRow {
                name: tag.short_name,
                target: tag.target.to_string(),
                commit,
            });
        }

        Ok(rows)
    })
    .await?;

    let can_admin = view.role.is_some_and(|role| role >= RepositoryRole::Admin);

    Ok(inertia::render(
        "Repositories/Tags",
        props! {
            repository => view.repository,
            owner => Profile::from(&view.owner),
            tags => rows,
            can_admin,
        },
    ))
}
