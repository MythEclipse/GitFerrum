use std::time::Duration;

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, invalid};

use crate::git::storage::RepositoryLock;
use crate::git::{GitError, blocking, edit, engine, storage};
use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::User;

/// Files larger than this cannot be saved from the browser editor.
const MAX_EDITABLE_BYTES: usize = 256 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct NewFileInput {
    #[validate(required, max_length(4096))]
    pub name: String,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
    #[validate(required, max_length(255))]
    pub branch: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateFileInput {
    #[validate(required, max_length(65_535))]
    pub content: String,
    #[serde(default)]
    pub message: Option<String>,
    #[validate(required, max_length(255))]
    pub branch: String,
    /// The blob id the editor loaded; when the file moved on since, the save is refused.
    #[serde(default)]
    pub base: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteFileInput {
    #[validate(required, max_length(255))]
    pub branch: String,
    #[serde(default)]
    pub message: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MoveFileInput {
    #[validate(required, max_length(4096))]
    pub from: String,
    #[validate(required, max_length(4096))]
    pub to: String,
    #[validate(required, max_length(255))]
    pub branch: String,
    #[serde(default)]
    pub message: Option<String>,
}

/// `GET /{owner}/{repo}/edit/{reference}/{*path}`: the editor for an existing text file.
pub async fn edit(
    auth: Auth<User>,
    Params((username, name, reference, path)): Params<(String, String, String, String)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_writable(&view)?;
    let path = edit::checked_path(&path).map_err(path_error)?;
    editor_page(&view, reference, path, false).await
}

/// `GET /{owner}/{repo}/new/{reference}`: the editor for a new file at the root of the branch.
pub async fn create_root(
    auth: Auth<User>,
    Params((username, name, reference)): Params<(String, String, String)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_writable(&view)?;
    editor_page(&view, reference, String::new(), true).await
}

/// `GET /{owner}/{repo}/new/{reference}/{*directory}`: the editor for a new file inside
/// `directory`. The path segments in the URL are the directory the file is created in.
pub async fn create(
    auth: Auth<User>,
    Params((username, name, reference, directory)): Params<(String, String, String, String)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    ensure_writable(&view)?;
    let directory = edit::checked_path(&directory).map_err(path_error)?;
    editor_page(&view, reference, directory, true).await
}

async fn editor_page(view: &Access, reference: String, path: String, creating: bool) -> laravel::Result<Page> {
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let (branch_for_git, path_for_git) = (reference.clone(), path.clone());
    let (exists, content, oid, branches) = blocking(move || {
        let repo = engine::open(&root, owner_id, repository_id)?;
        let branches: Vec<String> = engine::branches(&repo)?.into_iter().map(|b| b.short_name).collect();
        if !edit::branch_exists(&repo, &branch_for_git)? {
            return Ok((false, String::new(), None, branches));
        }
        let kind = edit::entry_kind(&repo, &branch_for_git, &path_for_git)?;
        if !creating && kind == Some("directory") {
            return Ok((false, String::new(), None, Vec::new()));
        }
        let oid = edit::file_oid(&repo, &branch_for_git, &path_for_git)?.map(|id| id.to_string());
        let content = if creating {
            String::new()
        } else {
            match edit::editable_file(&repo, &branch_for_git, &path_for_git)? {
                Some(file) => file.content,
                None => return Ok((false, String::new(), oid, branches)),
            }
        };

        Ok((!creating, content, oid, branches))
    })
    .await?;
    if !creating && branches.is_empty() {
        // A directory (or a branch that doesn't exist) has no text to edit.
        laravel::abort!(404);
    }

    let can_admin = view.can_administer();
    let repository = view.repository.clone();
    let owner = Profile::from(&view.owner);

    Ok(inertia::render(
        "Repositories/FileEdit",
        props! {
            repository,
            owner,
            path => path.clone(),
            name => if creating { String::new() } else { path.rsplit('/').next().unwrap_or("file").to_owned() },
            branch => reference,
            branches,
            content,
            oid,
            exists,
            creating,
            can_write => true,
            can_admin,
        },
    ))
}

/// `POST /{owner}/{repo}/files`: creates a new file in `branch` and commits it.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<NewFileInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_writable(&view)?;
    let path = match edit::new_file_path("", &form.name) {
        Ok(path) => path,
        Err(error) => invalid!(name => reason(error)),
    };
    let content = form.content.clone().unwrap_or_default();
    if content.len() > MAX_EDITABLE_BYTES {
        invalid!(content => "That file is too large to save from the browser.");
    }
    let message = commit_message(form.message.as_deref(), "Add", &path);
    commit(&view, &form.branch, &path, content, message, Kind::Create).await?;

    Ok(Redirect::to(file_url(&view, &form.branch, &path)).with("status", "File added."))
}

/// `PUT /{owner}/{repo}/files/{*path}`: saves the editor's content as a new commit.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, path)): Params<(String, String, String)>,
    Valid(form): Valid<UpdateFileInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_writable(&view)?;
    let path = edit::checked_path(&path).map_err(path_error)?;
    if form.content.len() > MAX_EDITABLE_BYTES {
        invalid!(content => "That file is too large to save from the browser.");
    }
    let message = commit_message(form.message.as_deref(), "Update", &path);
    let base = form.base.clone();
    commit(
        &view,
        &form.branch,
        &path,
        form.content.clone(),
        message,
        Kind::Update(base),
    )
    .await?;

    Ok(Redirect::to(file_url(&view, &form.branch, &path)).with("status", "File saved."))
}

/// `DELETE /{owner}/{repo}/files/{*path}`: removes the file in a new commit.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, path)): Params<(String, String, String)>,
    Valid(form): Valid<DeleteFileInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_writable(&view)?;
    let path = edit::checked_path(&path).map_err(path_error)?;
    let message = commit_message(form.message.as_deref(), "Delete", &path);
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let branch = form.branch.clone();
    let target = path.clone();
    let actor = signature(&view);
    let result = blocking(move || {
        let _lock = RepositoryLock::acquire(&root, owner_id, repository_id, Duration::from_secs(10))?;
        let repo = engine::open(&root, owner_id, repository_id)?;
        if !edit::is_file(&repo, &branch, &target)? {
            return Err(GitError::NotFound);
        }
        edit::commit_edits(
            &repo,
            &branch,
            &[edit::Edit::Delete { path: target }],
            &actor,
            &message,
            false,
        )?;

        Ok(())
    })
    .await;

    match result {
        Ok(()) => {}
        Err(GitError::NotFound) => laravel::abort!(404),
        Err(error) => return Err(error.into()),
    }

    Ok(Redirect::to(directory_url(&view, &form.branch, &path)).with("status", "File deleted."))
}

/// `POST /{owner}/{repo}/files/{*path}/move`: moves or renames a file in a new commit.
pub async fn move_file(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<MoveFileInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    ensure_writable(&view)?;
    let from = match edit::checked_path(&form.from) {
        Ok(path) => path,
        Err(error) => invalid!(from => reason(error)),
    };
    let to = match edit::checked_path(&form.to) {
        Ok(to) => to,
        Err(error) => invalid!(to => reason(error)),
    };
    if from == to {
        return Ok(Redirect::to(file_url(&view, &form.branch, &to)));
    }
    let message = format!("{} → {to}", commit_message(form.message.as_deref(), "Rename", &from));
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let branch = form.branch.clone();
    let actor = signature(&view);
    let (from_for_git, to_for_git) = (from.clone(), to.clone());
    let result = blocking(move || {
        let _lock = RepositoryLock::acquire(&root, owner_id, repository_id, Duration::from_secs(10))?;
        let repo = engine::open(&root, owner_id, repository_id)?;
        if !edit::is_file(&repo, &branch, &from_for_git)? {
            return Err(GitError::NotFound);
        }
        if edit::entry_kind(&repo, &branch, &to_for_git)?.is_some() {
            return Err(GitError::invalid("a file or directory already exists at the new path"));
        }
        let content = edit::read_text(&repo, &branch, &from_for_git)?
            .ok_or_else(|| GitError::invalid("binary or oversized files can't be moved here"))?;
        let edits = [
            edit::Edit::Upsert {
                path: to_for_git.clone(),
                content,
                executable: false,
            },
            edit::Edit::Delete { path: from_for_git },
        ];
        edit::commit_edits(&repo, &branch, &edits, &actor, &message, false)?;

        Ok(())
    })
    .await;

    match result {
        Ok(()) => {}
        Err(GitError::NotFound) => laravel::abort!(404),
        Err(GitError::Invalid(reason)) => invalid!(to => reason),
        Err(error) => return Err(error.into()),
    }

    Ok(Redirect::to(file_url(&view, &form.branch, &to)).with("status", "File moved."))
}

enum Kind {
    Create,
    /// The blob id the editor loaded; `Some` refuses a save when the file changed in between.
    Update(Option<String>),
}

fn ensure_writable(view: &Access) -> laravel::Result<()> {
    if !view.can_write() {
        laravel::abort!(403);
    }
    if view.repository.is_archived() {
        laravel::abort!(403);
    }

    Ok(())
}

fn signature(view: &Access) -> gix::actor::Signature {
    let user = view.signed_in();

    crate::git::merge::signature(&user.name, &user.email)
}

fn commit_message(message: Option<&str>, verb: &str, path: &str) -> String {
    match message.map(str::trim).filter(|message| !message.is_empty()) {
        Some(message) => message.to_owned(),
        None => format!("{verb} {path}"),
    }
}

fn reason(error: GitError) -> String {
    match error {
        GitError::Invalid(reason) => reason,
        other => other.to_string(),
    }
}

fn path_error(error: GitError) -> laravel::Error {
    InvalidInput::new().with("path", reason(error)).into()
}

async fn commit(
    view: &Access,
    branch: &str,
    path: &str,
    content: String,
    message: String,
    kind: Kind,
) -> laravel::Result<()> {
    let root = storage::root();
    let (owner_id, repository_id) = (view.repository.owner_id, view.repository.id);
    let actor = signature(view);
    let (branch_owned, path_owned) = (branch.to_owned(), path.to_owned());
    let creating = matches!(kind, Kind::Create);
    let result = blocking(move || {
        let _lock = RepositoryLock::acquire(&root, owner_id, repository_id, Duration::from_secs(10))?;
        let repo = engine::open(&root, owner_id, repository_id)?;
        let create_branch = match &kind {
            Kind::Create => {
                if edit::entry_kind(&repo, &branch_owned, &path_owned)?.is_some() {
                    return Err(GitError::invalid("a file or directory already exists at that path"));
                }
                !edit::has_branches(&repo)? && branch_owned == "main"
            }
            Kind::Update(base) => {
                if !edit::is_file(&repo, &branch_owned, &path_owned)? {
                    return Err(GitError::NotFound);
                }
                if let Some(base) = base.as_deref() {
                    let current = edit::file_oid(&repo, &branch_owned, &path_owned)?.map(|id| id.to_string());
                    if current.as_deref() != Some(base) {
                        return Err(GitError::invalid(
                            "the file changed since it was opened; reload the editor and merge your edits",
                        ));
                    }
                }
                false
            }
        };
        let edits = [edit::Edit::Upsert {
            path: path_owned,
            content: content.into_bytes(),
            executable: false,
        }];
        edit::commit_edits(&repo, &branch_owned, &edits, &actor, &message, create_branch)?;

        Ok(())
    })
    .await;

    match result {
        Ok(()) => Ok(()),
        Err(GitError::NotFound) => laravel::abort!(404),
        Err(GitError::Invalid(reason)) => {
            if creating {
                invalid!(name => reason);
            }
            invalid!(content => reason);
        }
        Err(error) => Err(error.into()),
    }
}

fn file_url(view: &Access, branch: &str, path: &str) -> String {
    format!(
        "/{}/{}/tree/{branch}/{path}",
        view.owner.username(),
        view.repository.name
    )
}

fn directory_url(view: &Access, branch: &str, path: &str) -> String {
    match path.rsplit_once('/') {
        Some((directory, _)) => format!(
            "/{}/{}/tree/{branch}/{directory}",
            view.owner.username(),
            view.repository.name
        ),
        None => format!("/{}/{}/tree/{branch}", view.owner.username(), view.repository.name),
    }
}
