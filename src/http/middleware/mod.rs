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
