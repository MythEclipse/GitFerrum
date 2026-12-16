use std::time::Duration;

use laravel::http::middleware::{LimitBody, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{git, lfs, metrics};

/// The Git Smart HTTP endpoints. They live outside the `web` group: no session, no CSRF token,
/// no Inertia — a git client sends none of those. Authentication is HTTP Basic in the handler.
pub fn routes(route: &mut Router) {
    route.get("/metrics", metrics::show);
    route.get("/{owner}/{repository}/info/refs", git::info_refs);
    route
        .post("/{owner}/{repository}/git-upload-pack", git::upload_pack)
        .middleware(LimitBody::megabytes(256))
        .middleware(Timeout::after(Duration::from_secs(300)));
    route
        .post("/{owner}/{repository}/git-receive-pack", git::receive_pack)
        .middleware(LimitBody::megabytes(256))
        .middleware(Timeout::after(Duration::from_secs(300)));
    route
        .post("/{owner}/{repository}/info/lfs/objects/batch", lfs::batch)
        .middleware(LimitBody::megabytes(1));
    route
        .put("/{owner}/{repository}/info/lfs/objects/{oid}", lfs::upload)
        .middleware(LimitBody::megabytes(512))
        .middleware(Timeout::after(Duration::from_secs(300)));
    route.get("/{owner}/{repository}/info/lfs/objects/{oid}", lfs::download);
    route.post("/{owner}/{repository}/info/lfs/objects/{oid}/verify", lfs::verify);
}
