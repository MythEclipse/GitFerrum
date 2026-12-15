use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    auth, browser, dashboard, personal_access_tokens, profiles, repositories, repository_collaborators, settings,
    settings_password, ssh_keys, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/dashboard", dashboard::show);

        route.get("/settings", settings::show);
        route.patch("/settings/profile", settings::update);
        route.put("/settings/password", settings_password::update);

        route.get("/settings/tokens", personal_access_tokens::index);
        route.post("/settings/tokens", personal_access_tokens::store);
        route.delete(
            "/settings/tokens/{personal_access_token}",
            personal_access_tokens::destroy,
        );

        route.get("/settings/ssh-keys", ssh_keys::index);
        route.post("/settings/ssh-keys", ssh_keys::store);
        route.delete("/settings/ssh-keys/{ssh_key}", ssh_keys::destroy);

        route.get("/repositories/create", repositories::create);
        route.post("/repositories", repositories::store);
    });

    route.get("/users/{username}", profiles::show);

    route.get("/{username}/{repository}", repositories::show);
    route.get("/{username}/{repository}/tree/{reference}", browser::tree_root);
    route.get("/{username}/{repository}/tree/{reference}/{*path}", browser::tree);
    route.get("/{username}/{repository}/raw/{reference}/{*path}", browser::raw);
    route.get("/{username}/{repository}/commit/{commit}", browser::commit);
    route.get("/{username}/{repository}/commits/{reference}", browser::commits_root);
    route.get("/{username}/{repository}/commits/{reference}/{*path}", browser::commits);
    route.get("/{username}/{repository}/blame/{reference}/{*path}", browser::blame);
    route.get("/{username}/{repository}/branches", browser::branches);
    route.get("/{username}/{repository}/tags", browser::tags);

    route.middleware(Authenticate).group(|route| {
        route.get("/{username}/{repository}/settings", repositories::edit);
        route.patch("/{username}/{repository}/settings", repositories::update);
        route.delete("/{username}/{repository}", repositories::destroy);
        route.post(
            "/{username}/{repository}/settings/collaborators",
            repository_collaborators::store,
        );
        route.delete(
            "/{username}/{repository}/settings/collaborators/{collaborator}",
            repository_collaborators::destroy,
        );
    });

    route.fallback(async || laravel::abort(404));
}
