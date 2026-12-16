use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::audit;
use crate::http::handlers::access::Access;
use crate::http::handlers::profiles::Profile;
use crate::models::{Discussion, DiscussionReply, User};
use crate::notifications;
use crate::support::references::References;

#[laravel::input]
#[validate(authenticated)]
pub struct DiscussionInput {
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(max_length(65_535))]
    pub body: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReplyInput {
    #[validate(required, max_length(65_535))]
    pub body: String,
}

#[derive(Serialize)]
pub struct DiscussionRow {
    pub number: i64,
    pub title: String,
    pub author: Profile,
    pub reply_count: u64,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct DiscussionView {
    pub number: i64,
    pub title: String,
    pub body_html: Option<String>,
    pub author: Profile,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Serialize)]
pub struct ReplyView {
    pub id: u64,
    pub author: Profile,
    pub body_html: String,
    pub created_at: Timestamp,
    pub can_delete: bool,
}

/// `GET /{owner}/{repo}/discussions`: every thread, newest first.
pub async fn index(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let rows: Vec<DiscussionRow> = Discussion::query()
        .filter(Discussion::repository_id.eq(view.repository.id))
        .with(Discussion::author)
        .with_count(Discussion::replies)
        .order_by(Discussion::number.desc())
        .get()
        .await?
        .iter()
        .map(|discussion| DiscussionRow {
            number: discussion.number,
            title: discussion.title.clone(),
            author: Profile::from(discussion.author.try_loaded().expect("discussions load their author")),
            reply_count: discussion.replies.count(),
            updated_at: discussion.updated_at,
        })
        .collect();

    Ok(inertia::render(
        "Repositories/Discussions",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            discussions => rows,
            can_write => view.can_write() && !view.repository.is_archived(),
            signed_in => view.user.is_some(),
            can_admin => view.can_administer(),
        },
    ))
}

/// `GET /{owner}/{repo}/discussions/{number}`: the thread with its replies.
pub async fn show(
    auth: Auth<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let discussion = find_discussion(&view.repository.id, number).await?;
    let replies = DiscussionReply::query()
        .filter(DiscussionReply::discussion_id.eq(discussion.id))
        .with(DiscussionReply::author)
        .order_by(DiscussionReply::created_at)
        .order_by(DiscussionReply::id)
        .get()
        .await?;

    let mut sources: Vec<&str> = Vec::new();
    if let Some(body) = discussion.body.as_deref() {
        sources.push(body);
    }
    for reply in &replies {
        sources.push(&reply.body);
    }
    let references = References::build(&view.owner, &view.repository, &sources).await?;

    let reply_views: Vec<ReplyView> = replies
        .iter()
        .map(|reply| ReplyView {
            id: reply.id,
            author: Profile::from(reply.author.try_loaded().expect("replies load their author")),
            body_html: references.render(&reply.body),
            created_at: reply.created_at,
            can_delete: view
                .user
                .as_ref()
                .is_some_and(|user| reply.can_delete(user, view.can_write())),
        })
        .collect();
    let discussion_view = DiscussionView {
        number: discussion.number,
        title: discussion.title.clone(),
        body_html: discussion.body.as_deref().map(|body| references.render(body)),
        author: Profile::from(discussion.author.try_loaded().expect("discussions load their author")),
        created_at: discussion.created_at,
        updated_at: discussion.updated_at,
    };

    Ok(inertia::render(
        "Repositories/DiscussionShow",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            discussion => discussion_view,
            replies => reply_views,
            can_write => view.can_write() && !view.repository.is_archived(),
            can_edit => view
                .user
                .as_ref()
                .is_some_and(|user| discussion.can_edit(user, view.can_write()) && !view.repository.is_archived()),
            signed_in => view.user.is_some(),
            can_admin => view.can_administer(),
        },
    ))
}

/// `GET /{owner}/{repo}/discussions/new`: the form for a new discussion.
pub async fn create(auth: Auth<User>, Params((username, name)): Params<(String, String)>) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }

    Ok(inertia::render(
        "Repositories/DiscussionCreate",
        props! {
            repository => view.repository.clone(),
            owner => Profile::from(&view.owner),
            can_admin => view.can_administer(),
        },
    ))
}

/// `POST /{owner}/{repo}/discussions`: starts a thread.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((username, name)): Params<(String, String)>,
    Valid(form): Valid<DiscussionInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let title = form.title.trim().to_owned();
    let body = form
        .body
        .as_deref()
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .map(str::to_owned);
    let number = Discussion::next_number(view.repository.id).await?;
    let discussion = create!(Discussion {
        repository: &view.repository,
        number,
        title: title.as_str(),
        body,
        author: view.signed_in(),
    })
    .await?;
    notifications::send_mentions(
        &view.repository,
        view.signed_in(),
        discussion.body.as_deref().unwrap_or_default(),
        &discussion.title,
        &notifications::path(&view.owner, &view.repository, "discussions", discussion.number),
    )
    .await?;

    Ok(
        redirect!(show, view.owner.username(), &view.repository.name, discussion.number)
            .with("status", "Discussion started."),
    )
}

/// `GET /{owner}/{repo}/discussions/{number}/edit`
pub async fn edit(
    auth: Auth<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Page> {
    let view = Access::load(&auth, &username, &name).await?;
    let discussion = find_discussion(&view.repository.id, number).await?;
    if !view.repository.is_archived()
        && view
            .user
            .as_ref()
            .is_some_and(|user| discussion.can_edit(user, view.can_write()))
    {
        return Ok(inertia::render(
            "Repositories/DiscussionEdit",
            props! {
                repository => view.repository.clone(),
                owner => Profile::from(&view.owner),
                discussion => DiscussionEditView {
                    number: discussion.number,
                    title: discussion.title.clone(),
                    body: discussion.body.clone(),
                },
                can_admin => view.can_administer(),
            },
        ));
    }

    laravel::abort!(403);
}

#[derive(Serialize)]
pub struct DiscussionEditView {
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
}

/// `PATCH /{owner}/{repo}/discussions/{number}`
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<DiscussionInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let mut discussion = find_discussion(&view.repository.id, number).await?;
    if !discussion.can_edit(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }
    let title = form.title.trim().to_owned();
    let body = form
        .body
        .as_deref()
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .map(str::to_owned);
    update!(discussion {
        title: title.as_str(),
        body,
    })
    .await?;

    Ok(
        redirect!(show, view.owner.username(), &view.repository.name, discussion.number)
            .with("status", "Discussion updated."),
    )
}

/// `DELETE /{owner}/{repo}/discussions/{number}`
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let discussion = find_discussion(&view.repository.id, number).await?;
    if !discussion.can_edit(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }
    let title = discussion.title.clone();
    discussion.delete().await?;
    audit::record(
        view.signed_in(),
        "discussion.deleted",
        format!(
            "Deleted discussion #{number} \"{title}\" in {}/{}",
            view.owner.username(),
            view.repository.name
        ),
    )
    .await?;

    Ok(redirect!(index, view.owner.username(), &view.repository.name).with("status", "Discussion deleted."))
}

/// `POST /{owner}/{repo}/discussions/{number}/replies`: answers a thread.
pub async fn store_reply(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number)): Params<(String, String, i64)>,
    Valid(form): Valid<ReplyInput>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let discussion = find_discussion(&view.repository.id, number).await?;
    create!(DiscussionReply {
        discussion: &discussion,
        author: view.signed_in(),
        body: form.body.as_str(),
    })
    .await?;
    notifications::send_mentions(
        &view.repository,
        view.signed_in(),
        &form.body,
        &discussion.title,
        &notifications::path(&view.owner, &view.repository, "discussions", discussion.number),
    )
    .await?;

    Ok(
        redirect!(show, view.owner.username(), &view.repository.name, discussion.number)
            .with("status", "Reply posted."),
    )
}

/// `DELETE /{owner}/{repo}/discussions/{number}/replies/{reply}`
pub async fn destroy_reply(
    Authenticated(user): Authenticated<User>,
    Params((username, name, number, reply)): Params<(String, String, i64, u64)>,
) -> laravel::Result<Redirect> {
    let view = Access::load_for(Some(user), &username, &name).await?;
    if view.repository.is_archived() {
        laravel::abort!(403);
    }
    let discussion = find_discussion(&view.repository.id, number).await?;
    let Some(row) =
        DiscussionReply::first_where(DiscussionReply::id.eq(reply) & DiscussionReply::discussion_id.eq(discussion.id))
            .await?
    else {
        laravel::abort!(404);
    };
    if !row.can_delete(view.signed_in(), view.can_write()) {
        laravel::abort!(403);
    }
    row.delete().await?;

    Ok(
        redirect!(show, view.owner.username(), &view.repository.name, discussion.number)
            .with("status", "Reply deleted."),
    )
}

async fn find_discussion(repository_id: &u64, number: i64) -> laravel::Result<Discussion> {
    let Some(discussion) = Discussion::query()
        .filter(Discussion::repository_id.eq(repository_id) & Discussion::number.eq(number))
        .with(Discussion::author)
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    Ok(discussion)
}
