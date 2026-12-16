use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::profiles::Profile;
use crate::models::{Notification, NotificationKind, User};

const PAGE_SIZE: u64 = 100;

#[derive(Serialize)]
pub struct NotificationRow {
    pub id: u64,
    pub kind: NotificationKind,
    pub actor: Profile,
    pub subject: String,
    pub url: String,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub unread: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let rows: Vec<NotificationRow> = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .with(Notification::actor)
        .order_by(Notification::created_at.desc())
        .order_by(Notification::id.desc())
        .limit(PAGE_SIZE)
        .get()
        .await?
        .iter()
        .map(|notification| NotificationRow {
            id: notification.id,
            kind: notification.kind,
            actor: Profile::from(notification.actor.try_loaded().expect("notifications load their actor")),
            subject: notification.subject.clone(),
            url: notification.url.clone(),
            read_at: notification.read_at,
            created_at: notification.created_at,
            unread: notification.is_unread(),
        })
        .collect();
    let unread = unread_count(&user.id).await?;

    Ok(inertia::render(
        "Notifications/Index",
        props! {
            notifications => rows,
            unread_count => unread,
        },
    ))
}

pub async fn mark_read(
    Authenticated(user): Authenticated<User>,
    Params((notification,)): Params<(u64,)>,
) -> laravel::Result<Redirect> {
    let Some(mut row) =
        Notification::first_where(Notification::id.eq(notification) & Notification::user_id.eq(user.id)).await?
    else {
        laravel::abort!(404);
    };
    if row.is_unread() {
        let now: Timestamp = laravel::now().into();
        update!(row { read_at: Some(now) }).await?;
    }

    Ok(Redirect::back())
}

pub async fn mark_all(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let now: Timestamp = laravel::now().into();
    let unread = Notification::query()
        .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
        .get()
        .await?;
    for mut row in unread {
        update!(row { read_at: Some(now) }).await?;
    }

    Ok(Redirect::back().with("status", "All notifications marked as read."))
}

/// How many notifications `user_id` hasn't opened yet; shared with every Inertia page.
pub async fn unread_count(user_id: &u64) -> laravel::Result<u64> {
    Notification::query()
        .filter(Notification::user_id.eq(user_id) & Notification::read_at.is_null())
        .count()
        .await
}
