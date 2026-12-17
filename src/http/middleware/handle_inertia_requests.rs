use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::notifications::unread_count;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user = request.user::<User>().await?;
        let unread = match &user {
            Some(user) => unread_count(&user.id).await?,
            None => 0,
        };
        let auth = json!({
            "user": user.map(|user| json!({
                "id": user.id,
                "username": user.username,
                "name": user.name,
                "is_admin": user.is_admin,
            })),
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            notifications_unread => unread,
            registration_enabled => crate::settings::get_bool(crate::settings::REGISTRATION_ENABLED, true).await?,
            auth,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
