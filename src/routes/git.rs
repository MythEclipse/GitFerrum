use std::time::Duration;

use laravel::http::middleware::{LimitBody, Throttle, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{git, lfs, metrics};

/// The Git Smart HTTP endpoints. They live outside the `web` group: no session, no CSRF token,
/// no Inertia — a git client sends none of those. Authentication is HTTP Basic in the handler.
pub fn routes(route: &mut Router) {
    route.get("/metrics", metrics::show);
    route
        .get("/{owner}/{repository}/info/refs", git::info_refs)
        .middleware(git_throttle());
    route
        .post("/{owner}/{repository}/git-upload-pack", git::upload_pack)
        .middleware(git_throttle())
        .middleware(LimitBody::megabytes(256))
        .middleware(Timeout::after(Duration::from_secs(300)));
    route
        .post("/{owner}/{repository}/git-receive-pack", git::receive_pack)
        .middleware(git_throttle())
        .middleware(LimitBody::megabytes(256))
        .middleware(Timeout::after(Duration::from_secs(300)));
    route
        .post("/{owner}/{repository}/info/lfs/objects/batch", lfs::batch)
        .middleware(git_throttle())
        .middleware(LimitBody::megabytes(1));
    route
        .put("/{owner}/{repository}/info/lfs/objects/{oid}", lfs::upload)
        .middleware(git_throttle())
        .middleware(LimitBody::megabytes(512))
        .middleware(Timeout::after(Duration::from_secs(300)));
    route
        .get("/{owner}/{repository}/info/lfs/objects/{oid}", lfs::download)
        .middleware(git_throttle());
    route
        .post("/{owner}/{repository}/info/lfs/objects/{oid}/verify", lfs::verify)
        .middleware(git_throttle());
}

/// Git HTTP and LFS share one per-client budget so clones, pushes and LFS transfers can't flood
/// the server; the limit is generous for normal git clients (a clone is two requests).
fn git_throttle() -> Throttle {
    Throttle::per_minute(120).bucket("git-http")
}
