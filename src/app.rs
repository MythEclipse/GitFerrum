use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TrimStrings;
use laravel::{Application, inertia, model};

use crate::http::middleware::{
    HandleInertiaRequests, example_middleware, maintenance_mode, record_request_metrics, reject_deleted_accounts,
};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .routes(routes::git::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // The TLS-terminating reverse proxy runs on loopback, so its
            // X-Forwarded-* headers are trusted and the client IP is read from
            // X-Forwarded-For. Without this every request looks like 127.0.0.1 and
            // URLs generated from the request come out as http://.
            middleware.trust_proxies(["127.0.0.1", "::1"]);
            middleware.append(record_request_metrics);
            middleware.append(maintenance_mode);
            // The file editor posts the exact bytes of a file; trimming its content would
            // silently drop leading/trailing whitespace and the trailing newline.
            middleware.replace(TrimStrings::except(["content"]));
            middleware.web(|web| {
                web.append(reject_deleted_accounts)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
