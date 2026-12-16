use laravel::http::{Response, StatusCode};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::git::browse;
use crate::git::{self, engine, storage};
use crate::models::{Owner, PersonalAccessToken, Repository, User, Visibility};

const PER_PAGE: usize = 25;

#[laravel::query]
pub struct CommitQuery {
    pub reference: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
pub struct UserPayload {
    pub id: u64,
    pub username: String,
    pub name: String,
    pub bio: Option<String>,
    pub created_at: Timestamp,
}

impl From<&User> for UserPayload {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            username: user.username.clone(),
            name: user.name.clone(),
            bio: user.bio.clone(),
            created_at: user.created_at,
        }
    }
}

#[derive(Serialize)]
pub struct RepositoryPayload {
    pub id: u64,
    pub owner: String,
    pub name: String,
    pub description: Option<String>,
    pub visibility: Visibility,
    pub default_branch: String,
    pub archived: bool,
    pub pushed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub clone_url: String,
    pub web_url: String,
}

fn repository_payload(repository: &Repository, owner: &Owner) -> RepositoryPayload {
    RepositoryPayload {
        id: repository.id,
        owner: owner.username().to_owned(),
        name: repository.name.clone(),
        description: repository.description.clone(),
        visibility: repository.visibility,
        default_branch: repository.default_branch.clone(),
        archived: repository.is_archived(),
        pushed_at: repository.pushed_at,
        created_at: repository.created_at,
        updated_at: repository.updated_at,
        clone_url: format!("/{}/{}.git", owner.username(), repository.name),
        web_url: format!("/{}/{}", owner.username(), repository.name),
    }
}

/// Resolves a personal access token from `Authorization: Bearer`, the API's credential.
async fn authenticate(request: &Request) -> laravel::Result<Option<User>> {
    let Some(value) = request.header("authorization") else {
        return Ok(None);
    };
    let Some(token) = value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer ")) else {
        return Ok(None);
    };
    let Some(token) = PersonalAccessToken::find_valid(token.trim()).await? else {
        return Ok(None);
    };
    let Some(user) = User::first_where(User::id.eq(token.user_id)).await? else {
        return Ok(None);
    };
    if user.is_suspended() {
        return Ok(None);
    }
    token.touch_last_used().await?;

    Ok(Some(user))
}

fn unauthenticated() -> Response {
    (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Unauthenticated." }))).into_response()
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, Json(json!({ "message": "Not found." }))).into_response()
}

pub async fn user(request: Request) -> laravel::Result<Response> {
    let Some(user) = authenticate(&request).await? else {
        return Ok(unauthenticated());
    };

    Ok(Json(json!({
        "user": UserPayload::from(&user),
        "email": user.email,
        "is_admin": user.is_admin,
    }))
    .into_response())
}

pub async fn show_user(Params(username): Params<String>) -> laravel::Result<Response> {
    let Some(user) = User::first_where(User::username.eq(&username)).await? else {
        return Ok(not_found());
    };

    Ok(Json(UserPayload::from(&user)).into_response())
}

pub async fn user_repositories(Params(username): Params<String>) -> laravel::Result<Response> {
    let Some(owner) = User::first_where(User::username.eq(&username)).await? else {
        return Ok(not_found());
    };
    let repositories = Repository::query()
        .filter(
            Repository::owner_id.eq(owner.id)
                & Repository::organization_id.is_null()
                & Repository::visibility.eq(Visibility::Public),
        )
        .order_by(Repository::updated_at.desc())
        .order_by(Repository::id.desc())
        .get()
        .await?;
    let owner = Owner::User(owner);
    let payload: Vec<RepositoryPayload> = repositories
        .iter()
        .map(|repository| repository_payload(repository, &owner))
        .collect();

    Ok(Json(payload).into_response())
}

async fn visible_repository(
    request: &Request,
    owner: &str,
    name: &str,
) -> laravel::Result<Option<(Repository, Owner)>> {
    let Some((repository, owner)) = Repository::lookup(owner, name).await? else {
        return Ok(None);
    };
    let user = authenticate(request).await?;
    if !repository.can_read(user.as_ref()).await? {
        return Ok(None);
    }

    Ok(Some((repository, owner)))
}

pub async fn show_repository(
    Params((owner, name)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    Ok(Json(repository_payload(&repository, &owner)).into_response())
}

pub async fn branches(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let branches = git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;

        Ok(engine::branches(&repo)?
            .into_iter()
            .map(|branch| json!({ "name": branch.short_name, "target": branch.target.to_string() }))
            .collect::<Vec<_>>())
    })
    .await?;

    Ok(Json(json!({ "default_branch": repository.default_branch, "branches": branches })).into_response())
}

pub async fn tags(Params((owner, name)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let tags = git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;

        Ok(engine::tags(&repo)?
            .into_iter()
            .map(|tag| {
                json!({
                    "name": tag.short_name,
                    "target": tag.target.to_string(),
                    "peeled": tag.peeled.map(|peeled| peeled.to_string()),
                })
            })
            .collect::<Vec<_>>())
    })
    .await?;

    Ok(Json(json!({ "tags": tags })).into_response())
}

pub async fn commits(
    Params((owner, name)): Params<(String, String)>,
    Query(query): Query<CommitQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let Some((repository, _owner)) = visible_repository(&request, &owner, &name).await? else {
        return Ok(not_found());
    };

    let root = storage::root();
    let (owner_id, repository_id) = (repository.owner_id, repository.id);
    let reference = query.reference.unwrap_or_else(|| repository.default_branch.clone());
    let offset = (query.page as usize - 1) * PER_PAGE;

    let data = git::blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let Some(commit) = engine::resolve_commit(&repo, &reference)? else {
            return Ok(None);
        };
        let (commits, has_more) = browse::history(&repo, commit, offset, PER_PAGE)?;

        Ok(Some((commits, has_more)))
    })
    .await?;

    let Some((commits, has_more)) = data else {
        return Ok(not_found());
    };
    let commits: Vec<serde_json::Value> = commits
        .into_iter()
        .map(|commit| {
            json!({
                "id": commit.id,
                "short_id": commit.short_id,
                "title": commit.title,
                "message": commit.message,
                "author": commit.author,
                "committer": commit.committer,
                "parents": commit.parents,
                "tree": commit.tree,
                "web_url": format!("/{}/{}/commit/{}", owner, name, commit.id),
            })
        })
        .collect();

    Ok(Json(json!({ "commits": commits, "page": query.page, "has_more": has_more })).into_response())
}

pub async fn openapi() -> Json<serde_json::Value> {
    Json(json!({
        "openapi": "3.1.0",
        "info": {
            "title": "GitFerrum API",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "components": {
            "securitySchemes": {
                "bearerAuth": { "type": "http", "scheme": "bearer" }
            }
        },
        "paths": {
            "/api/user": { "get": { "summary": "The authenticated user", "security": [{ "bearerAuth": [] }] } },
            "/api/users/{username}": { "get": { "summary": "A public user profile" } },
            "/api/users/{username}/repositories": { "get": { "summary": "A user's public repositories" } },
            "/api/repositories/{owner}/{repository}": { "get": { "summary": "Repository metadata" } },
            "/api/repositories/{owner}/{repository}/branches": { "get": { "summary": "Branches" } },
            "/api/repositories/{owner}/{repository}/tags": { "get": { "summary": "Tags" } },
            "/api/repositories/{owner}/{repository}/commits": {
                "get": {
                    "summary": "Commit history",
                    "parameters": [
                        { "name": "reference", "in": "query", "schema": { "type": "string" } },
                        { "name": "page", "in": "query", "schema": { "type": "integer", "minimum": 1 } }
                    ]
                }
            }
        }
    }))
}
