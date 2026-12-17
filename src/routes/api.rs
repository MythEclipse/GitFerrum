use laravel::http::middleware::{LimitBody, Throttle};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{api, composer, crates, npm, packages, workflows};

pub fn routes(route: &mut Router) {
    route.middleware(Throttle::per_minute(60).bucket("api")).group(|route| {
        route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

        route.get("/user", api::user);
        route.get("/users/{username}", api::show_user);
        route.get("/users/{username}/repositories", api::user_repositories);
        route.get("/repositories/{owner}/{repository}", api::show_repository);
        route.get("/repositories/{owner}/{repository}/branches", api::branches);
        route.get("/repositories/{owner}/{repository}/tags", api::tags);
        route.get("/repositories/{owner}/{repository}/commits", api::commits);
        route.get(
            "/repositories/{owner}/{repository}/commits/{sha}/statuses",
            api::commit_statuses,
        );
        route.post("/repositories/{owner}/{repository}/statuses/{sha}", api::create_status);
        route.get("/repositories/{owner}/{repository}/packages", packages::index);
        route
            .put(
                "/repositories/{owner}/{repository}/packages/{package}/{version}",
                packages::upload,
            )
            .middleware(LimitBody::megabytes(64));
        route.get(
            "/repositories/{owner}/{repository}/packages/{package}/{version}",
            packages::download,
        );
        route.delete(
            "/repositories/{owner}/{repository}/packages/{package}/{version}",
            packages::destroy,
        );
        route.post(
            "/repositories/{owner}/{repository}/actions/workflows/{workflow}/dispatches",
            workflows::dispatch_api,
        );
        route.get("/repositories/{owner}/{repository}/runners", workflows::list_runners);
        route.post("/repositories/{owner}/{repository}/runners", workflows::register_runner);
        route.delete(
            "/repositories/{owner}/{repository}/runners/{runner}",
            workflows::revoke_runner,
        );
        route.post("/runner/jobs/claim", workflows::claim_job);
        route.post("/runner/jobs/{job}/logs", workflows::post_logs);
        route.post("/runner/jobs/{job}/complete", workflows::complete_job);
        route
            .post("/runner/jobs/{job}/artifacts/{name}", workflows::upload_artifact)
            .middleware(LimitBody::megabytes(64));
        route.get(
            "/repositories/{owner}/{repository}/actions/runs/{run}/artifacts",
            workflows::list_artifacts,
        );
        route.get(
            "/repositories/{owner}/{repository}/actions/runs/{run}/artifacts/{name}",
            workflows::download_artifact,
        );
        route.delete(
            "/repositories/{owner}/{repository}/actions/runs/{run}/artifacts/{name}",
            workflows::delete_artifact,
        );
        route.get("/crates/{owner}/{repository}/index/config.json", crates::config);
        route.get("/crates/{owner}/{repository}/index/{*path}", crates::index);
        route
            .put("/crates/{owner}/{repository}/api/v1/crates/new", crates::publish)
            .middleware(LimitBody::megabytes(64));
        route.get(
            "/crates/{owner}/{repository}/crates/{crate}/{version}/download",
            crates::download,
        );
        route.get("/npm/{owner}/{repository}/{package}", npm::packument);
        route.get("/npm/{owner}/{repository}/{package}/-/{filename}", npm::download);
        route
            .put("/npm/{owner}/{repository}/{package}", npm::publish)
            .middleware(LimitBody::megabytes(64));
        route.get("/composer/{owner}/{repository}/packages.json", composer::root);
        route.get(
            "/composer/{owner}/{repository}/p2/{vendor}/{package}",
            composer::metadata,
        );
        route.get(
            "/composer/{owner}/{repository}/dists/{vendor}/{package}/{version}",
            composer::download,
        );
        route
            .put("/composer/{owner}/{repository}/{vendor}/{package}", composer::publish)
            .middleware(LimitBody::megabytes(64));
        route.get("/openapi.json", api::openapi);
    });
}
