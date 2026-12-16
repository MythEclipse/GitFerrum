use laravel::http::{Next, Request, Response, StatusCode, header, middleware};
use laravel::prelude::*;

use crate::settings;

/// While maintenance mode is on, every request except health, metrics, login/logout and the
/// admin area (so an administrator can sign in and turn it off) gets a plain 503 response.
#[middleware]
pub async fn maintenance_mode(request: Request, next: Next) -> Response {
    let path = request.path().to_owned();
    let excluded = path == "/up"
        || path == "/metrics"
        || path == "/login"
        || path == "/logout"
        || path.starts_with("/admin")
        || path.starts_with("/build/");
    if excluded {
        return next.run(request).await;
    }
    if !settings::get_bool(settings::MAINTENANCE_MODE, false)
        .await
        .unwrap_or(false)
    {
        return next.run(request).await;
    }
    let mut response = "GitFerrum is down for maintenance. Please try again later.\n"
        .to_owned()
        .into_response();
    *response.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("text/plain; charset=utf-8"),
    );

    response
}
