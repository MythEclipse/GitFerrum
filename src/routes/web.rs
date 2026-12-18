use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    admin, auth, branch_protections, browser, dashboard, deploy_keys, discussions, email_verification, files,
    issue_comments, issues, labels, milestones, mirror, notifications, organization_invitations, organizations,
    packages, password_reset, personal_access_tokens, profiles, pull_request_comments, pull_request_inline_comments,
    pull_request_reviewers, pull_request_reviews, pull_requests, reactions, releases, repositories,
    repository_collaborators, settings, settings_password, social, ssh_keys, teams, two_factor, webhooks, welcome,
    wiki, workflows,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/email/verify/{token}", email_verification::verify);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route
            .post("/register", auth::register)
            .middleware(Throttle::per_minute(10).bucket("auth"));
        route.get("/auth/{provider}/redirect", social::redirect);
        route.get("/auth/{provider}/callback", social::callback);
        route.get("/two-factor-challenge", two_factor::show_challenge);
        route
            .post("/two-factor-challenge", two_factor::challenge)
            .middleware(Throttle::per_minute(10).bucket("two-factor"));
        route.get("/forgot-password", password_reset::show_forgot);
        route
            .post("/forgot-password", password_reset::send_link)
            .middleware(Throttle::per_minute(5).bucket("password-reset"));
        route.get("/reset-password/{token}", password_reset::show_reset);
        route
            .post("/reset-password", password_reset::reset)
            .middleware(Throttle::per_minute(10).bucket("password-reset"));
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(10).bucket("auth"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/dashboard", dashboard::show);

        route.get("/settings", settings::show);
        route.patch("/settings/profile", settings::update);
        route.delete("/settings/account", settings::destroy_account);
        route
            .post("/email/verification-notification", email_verification::send)
            .middleware(Throttle::per_minute(5).bucket("email-verification"));
        route.put("/settings/password", settings_password::update);
        route.get("/settings/two-factor", two_factor::show);
        route.post("/settings/two-factor", two_factor::start);
        route.post("/settings/two-factor/confirm", two_factor::confirm);
        route.delete("/settings/two-factor", two_factor::disable);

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

        route.post("/organizations", organizations::store);
        route.get("/organizations/{slug}/edit", organizations::edit);
        route.put("/organizations/{slug}", organizations::update);
        route.delete("/organizations/{slug}", organizations::destroy);
        route.post("/organizations/{slug}/repositories", organizations::create_repository);
        route.post("/organizations/{slug}/teams", teams::store);
        route.put("/organizations/{slug}/teams/{team}", teams::update);
        route.delete("/organizations/{slug}/teams/{team}", teams::destroy);
        route.post("/organizations/{slug}/teams/{team}/members", teams::add_member);
        route.put(
            "/organizations/{slug}/teams/{team}/members/{username}",
            teams::update_member_role,
        );
        route.delete(
            "/organizations/{slug}/teams/{team}/members/{username}",
            teams::remove_member,
        );
        route.post(
            "/organizations/{slug}/teams/{team}/repositories",
            teams::grant_repository,
        );
        route.delete(
            "/organizations/{slug}/teams/{team}/repositories/{repository}",
            teams::revoke_repository,
        );
        route.post("/organizations/{slug}/invitations", organization_invitations::store);
        route.delete(
            "/organizations/{slug}/invitations/{invitation}",
            organization_invitations::revoke,
        );
        route.post("/invitations/{invitation}/accept", organization_invitations::accept);
        route.delete("/invitations/{invitation}", organization_invitations::decline);
        route.post("/organizations/{slug}/members", organizations::add_member);
        route.put(
            "/organizations/{slug}/members/{username}",
            organizations::update_member_role,
        );
        route.delete("/organizations/{slug}/members/{username}", organizations::remove_member);
    });

    route.get("/organizations", organizations::index);
    route.get("/organizations/new", organizations::create);
    route.get("/organizations/{slug}", organizations::show);
    route.get("/organizations/{slug}/teams", teams::index);
    route.get("/organizations/{slug}/teams/{team}", teams::show);

    route.get("/users/{username}", profiles::show);

    route.get("/{username}/{repository}", repositories::show);
    route.get("/{username}/{repository}/tree/{reference}", browser::tree_root);
    route.get("/{username}/{repository}/tree/{reference}/{*path}", browser::tree);
    route.get("/{username}/{repository}/raw/{reference}/{*path}", browser::raw);
    route.get("/{username}/{repository}/commit/{commit}", browser::commit);
    route.get("/{username}/{repository}/commits/{reference}", browser::commits_root);
    route.get("/{username}/{repository}/commits/{reference}/{*path}", browser::commits);
    route.get("/{username}/{repository}/blame/{reference}/{*path}", browser::blame);
    route.middleware(Authenticate).group(|route| {
        route.get("/{username}/{repository}/edit/{reference}/{*path}", files::edit);
        route.get("/{username}/{repository}/new/{reference}", files::create_root);
        route.get("/{username}/{repository}/new/{reference}/{*path}", files::create);
        route.post("/{username}/{repository}/files", files::store);
        route.post("/{username}/{repository}/files/move", files::move_file);
        route.put("/{username}/{repository}/files/{*path}", files::update);
        route.delete("/{username}/{repository}/files/{*path}", files::destroy);
    });
    route.get("/{username}/{repository}/branches", browser::branches);
    route.get("/{username}/{repository}/tags", browser::tags);

    route.get("/{username}/{repository}/issues", issues::index);
    route.get("/{username}/{repository}/issues/{number}", issues::show);
    route.get("/{username}/{repository}/labels", labels::index);
    route.get("/{username}/{repository}/milestones", milestones::index);
    route.get("/{username}/{repository}/releases", releases::index);
    route.get("/{username}/{repository}/packages", packages::page);
    route.get("/{username}/{repository}/actions", workflows::index);
    route.post("/{username}/{repository}/actions/runs", workflows::store);
    route.get("/{username}/{repository}/actions/runs/{run}", workflows::show);
    route.post("/{username}/{repository}/actions/runs/{run}/cancel", workflows::cancel);
    route.get("/{username}/{repository}/releases/{release}", releases::show);

    route.get("/{username}/{repository}/pulls", pull_requests::index);
    route.get("/{username}/{repository}/pulls/{number}", pull_requests::show);

    route.get("/{username}/{repository}/discussions", discussions::index);
    route.get("/{username}/{repository}/discussions/{number}", discussions::show);
    route.middleware(Authenticate).group(|route| {
        route.post("/{username}/{repository}/reactions", reactions::toggle);
        route.get("/{username}/{repository}/discussions/new", discussions::create);
        route.post("/{username}/{repository}/discussions", discussions::store);
        route.get("/{username}/{repository}/discussions/{number}/edit", discussions::edit);
        route.patch("/{username}/{repository}/discussions/{number}", discussions::update);
        route.delete("/{username}/{repository}/discussions/{number}", discussions::destroy);
        route.post(
            "/{username}/{repository}/discussions/{number}/replies",
            discussions::store_reply,
        );
        route.delete(
            "/{username}/{repository}/discussions/{number}/replies/{reply}",
            discussions::destroy_reply,
        );
    });

    route.get("/{username}/{repository}/wiki", wiki::index);
    route.middleware(Authenticate).group(|route| {
        route.get("/{username}/{repository}/wiki/new", wiki::create);
        route.post("/{username}/{repository}/wiki", wiki::store);
        route.get("/{username}/{repository}/wiki/{slug}/edit", wiki::edit);
        route.patch("/{username}/{repository}/wiki/{slug}", wiki::update);
        route.delete("/{username}/{repository}/wiki/{slug}", wiki::destroy);
    });
    route.get("/{username}/{repository}/wiki/{slug}", wiki::show);

    route.middleware(Authenticate).group(|route| {
        route.post("/{username}/{repository}/star", social::star);
        route.delete("/{username}/{repository}/star", social::unstar);
        route.post("/{username}/{repository}/watch", social::watch);
        route.delete("/{username}/{repository}/watch", social::unwatch);
        route.post("/users/{username}/follow", social::follow);
        route.delete("/users/{username}/follow", social::unfollow);

        route.get("/admin", admin::index);
        route.get("/admin/users", admin::users);
        route.post("/admin/users/{user}/suspend", admin::suspend);
        route.post("/admin/users/{user}/unsuspend", admin::unsuspend);
        route.patch("/admin/users/{user}/admin", admin::set_admin);
        route.get("/admin/repositories", admin::repositories);
        route.delete("/admin/repositories/{repository}", admin::destroy_repository);
        route.get("/admin/audit", admin::audit);
        route.get("/admin/organizations", admin::organizations);
        route.delete("/admin/organizations/{organization}", admin::destroy_organization);
        route.get("/admin/health", admin::health);
        route.get("/admin/jobs", admin::jobs);
        route.get("/admin/tokens", admin::tokens);
        route.delete("/admin/tokens/{token}", admin::revoke_token);
        route.get("/admin/settings", admin::settings);
        route.patch("/admin/settings", admin::update_settings);

        route.get("/notifications", notifications::index);
        route.post("/notifications/read-all", notifications::mark_all);
        route.patch("/notifications/{notification}", notifications::mark_read);

        route.get("/{username}/{repository}/settings", repositories::edit);
        route.patch("/{username}/{repository}/mirror", mirror::update);
        route.post("/{username}/{repository}/mirror/sync", mirror::sync);
        route.delete("/{username}/{repository}/mirror", mirror::destroy);
        route.post("/{username}/{repository}/deploy-keys", deploy_keys::store);
        route.delete(
            "/{username}/{repository}/deploy-keys/{deploy_key}",
            deploy_keys::destroy,
        );
        route.patch("/{username}/{repository}/settings", repositories::update);
        route.patch("/{username}/{repository}/rename", repositories::rename);
        route.patch("/{username}/{repository}/lfs-quota", repositories::update_lfs_quota);
        route.post("/{username}/{repository}/fork", repositories::fork);
        route.post("/{username}/{repository}/transfer", repositories::transfer);
        route.delete("/{username}/{repository}", repositories::destroy);
        route.get("/{username}/{repository}/settings/webhooks", webhooks::index);
        route.post("/{username}/{repository}/settings/webhooks", webhooks::store);
        route.patch("/{username}/{repository}/settings/webhooks/{webhook}", webhooks::update);
        route.delete(
            "/{username}/{repository}/settings/webhooks/{webhook}",
            webhooks::destroy,
        );

        route.get("/{username}/{repository}/settings/branches", branch_protections::index);
        route.post("/{username}/{repository}/settings/branches", branch_protections::store);
        route.patch(
            "/{username}/{repository}/settings/branches/{protection}",
            branch_protections::update,
        );
        route.delete(
            "/{username}/{repository}/settings/branches/{protection}",
            branch_protections::destroy,
        );
        route.post(
            "/{username}/{repository}/settings/collaborators",
            repository_collaborators::store,
        );
        route.delete(
            "/{username}/{repository}/settings/collaborators/{collaborator}",
            repository_collaborators::destroy,
        );

        route.get("/{username}/{repository}/issues/new", issues::create);
        route.post("/{username}/{repository}/issues", issues::store);
        route.get("/{username}/{repository}/issues/{number}/edit", issues::edit);
        route.patch("/{username}/{repository}/issues/{number}", issues::update);
        route.patch("/{username}/{repository}/issues/{number}/state", issues::update_state);
        route.delete("/{username}/{repository}/issues/{number}", issues::destroy);
        route.post(
            "/{username}/{repository}/issues/{number}/comments",
            issue_comments::store,
        );
        route.delete(
            "/{username}/{repository}/issues/{number}/comments/{comment}",
            issue_comments::destroy,
        );

        route.post("/{username}/{repository}/labels", labels::store);
        route.patch("/{username}/{repository}/labels/{label}", labels::update);
        route.delete("/{username}/{repository}/labels/{label}", labels::destroy);
        route.post("/{username}/{repository}/milestones", milestones::store);
        route.patch("/{username}/{repository}/milestones/{milestone}", milestones::update);
        route.delete("/{username}/{repository}/milestones/{milestone}", milestones::destroy);

        route.get("/{username}/{repository}/releases/new", releases::create);
        route.post("/{username}/{repository}/releases", releases::store);
        route.get("/{username}/{repository}/releases/{release}/edit", releases::edit);
        route.patch("/{username}/{repository}/releases/{release}", releases::update);
        route.delete("/{username}/{repository}/releases/{release}", releases::destroy);

        route.get("/{username}/{repository}/pulls/new", pull_requests::create);
        route.post("/{username}/{repository}/pulls", pull_requests::store);
        route.get("/{username}/{repository}/pulls/{number}/edit", pull_requests::edit);
        route.patch("/{username}/{repository}/pulls/{number}", pull_requests::update);
        route.patch(
            "/{username}/{repository}/pulls/{number}/state",
            pull_requests::update_state,
        );
        route.delete("/{username}/{repository}/pulls/{number}", pull_requests::destroy);
        route.post("/{username}/{repository}/pulls/{number}/merge", pull_requests::merge);
        route.post(
            "/{username}/{repository}/pulls/{number}/comments",
            pull_request_comments::store,
        );
        route.delete(
            "/{username}/{repository}/pulls/{number}/comments/{comment}",
            pull_request_comments::destroy,
        );
        route.post(
            "/{username}/{repository}/pulls/{number}/inline-comments",
            pull_request_inline_comments::store,
        );
        route.delete(
            "/{username}/{repository}/pulls/{number}/inline-comments/{comment}",
            pull_request_inline_comments::destroy,
        );
        route.post(
            "/{username}/{repository}/pulls/{number}/inline-comments/{comment}/resolve",
            pull_request_inline_comments::resolve,
        );
        route.delete(
            "/{username}/{repository}/pulls/{number}/inline-comments/{comment}/resolve",
            pull_request_inline_comments::reopen,
        );
        route.post(
            "/{username}/{repository}/pulls/{number}/reviews",
            pull_request_reviews::store,
        );
        route.delete(
            "/{username}/{repository}/pulls/{number}/reviews/{review}",
            pull_request_reviews::dismiss,
        );
        route.post(
            "/{username}/{repository}/pulls/{number}/reviewers",
            pull_request_reviewers::store,
        );
        route.delete(
            "/{username}/{repository}/pulls/{number}/reviewers/{reviewer}",
            pull_request_reviewers::destroy,
        );
    });

    route.fallback(async || laravel::abort(404));
}
