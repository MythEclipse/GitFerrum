mod handle_inertia_requests;
mod maintenance;
mod metrics;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use maintenance::maintenance_mode;
pub use metrics::record_request_metrics;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Signs out an account that was deleted while a session was still open and sends it to the
/// login page; every other signed-in request passes unchanged.
#[middleware]
pub async fn reject_deleted_accounts(
    auth: laravel::auth::Auth<crate::models::User>,
    request: Request,
    next: Next,
) -> Response {
    if let Some(user) = auth.user().await.unwrap_or(None)
        && user.is_deleted()
    {
        let _ = auth.logout().await;

        return Redirect::to("/login").into_response();
    }

    next.run(request).await
}
