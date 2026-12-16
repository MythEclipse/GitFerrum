use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use app::models::{CollaboratorRole, Repository, RepositoryCollaborator, User, Visibility};

async fn repository(owner: &User, name: &str) -> laravel::Result<Repository> {
    create!(Repository::factory() {
        owner: owner,
        name: name,
        visibility: Visibility::Public,
    })
    .await
}

#[laravel::test]
async fn wiki_pages_are_created_listed_rendered_edited_and_deleted(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let repository = repository(&alice, "forge").await?;
    let base = format!("/{}/forge", alice.username);
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &bob,
        role: CollaboratorRole::Write,
    })
    .await?;
    create!(RepositoryCollaborator {
        repository: &repository,
        user: &reader,
        role: CollaboratorRole::Read,
    })
    .await?;

    // Guests can't create; read access isn't write access.
    app.post(format!("{base}/wiki"))
        .form([("title", "Hello, World!"), ("body", "body")])
        .await
        .assert_redirect_contains("/login");
    app.post(format!("{base}/wiki"))
        .acting_as(&reader)
        .form([("title", "Hello, World!"), ("body", "body")])
        .await
        .assert_forbidden();
    app.get(format!("{base}/wiki/new"))
        .acting_as(&reader)
        .await
        .assert_forbidden();

    let body = format!("Intro from @{}", bob.username);
    app.post(format!("{base}/wiki"))
        .acting_as(&alice)
        .form([("title", "Hello, World!"), ("body", body.as_str())])
        .await
        .assert_redirect();

    let index = app.get(format!("{base}/wiki")).await.assert_inertia();
    index
        .has_count("pages", 1)
        .equals("pages.0.slug", "hello-world")
        .equals("pages.0.title", "Hello, World!")
        .equals("pages.0.author.username", alice.username.clone())
        .equals("can_write", false);

    // A guest reads the rendered page; mentions become links.
    let page = app.get(format!("{base}/wiki/hello-world")).await.assert_inertia();
    page.equals("page.title", "Hello, World!")
        .equals("page.author.username", alice.username.clone());
    let html = page
        .prop("page.body_html")
        .and_then(|value| value.as_str())
        .expect("the page body is rendered");
    assert!(html.contains(&format!("href=\"/users/{}\"", bob.username)), "{html}");

    // Duplicate title and a title without letters or digits are validation errors.
    app.post(format!("{base}/wiki"))
        .acting_as(&alice)
        .json(json!({ "title": "Hello, World!", "body": "again" }))
        .await
        .assert_status(422);
    app.post(format!("{base}/wiki"))
        .acting_as(&alice)
        .json(json!({ "title": "!!!", "body": "nothing to slug" }))
        .await
        .assert_status(422);

    // A writer can add a second page.
    app.post(format!("{base}/wiki"))
        .acting_as(&bob)
        .form([("title", "User Guide"), ("body", "guide")])
        .await
        .assert_redirect();
    // ... but not overwrite an existing page's title into a collision.
    app.patch(format!("{base}/wiki/user-guide"))
        .acting_as(&bob)
        .json(json!({ "title": "Hello World", "body": "guide" }))
        .await
        .assert_status(422);

    // Editing changes the title (so the slug) and the body.
    app.patch(format!("{base}/wiki/hello-world"))
        .acting_as(&alice)
        .form([("title", "Hello Again"), ("body", "fresh words")])
        .await
        .assert_redirect();
    app.get(format!("{base}/wiki/hello-world")).await.assert_not_found();
    let edited = app.get(format!("{base}/wiki/hello-again")).await.assert_inertia();
    edited
        .equals("page.title", "Hello Again")
        .equals("page.body", "fresh words");

    let form = app
        .get(format!("{base}/wiki/hello-again/edit"))
        .acting_as(&alice)
        .await
        .assert_inertia();
    form.equals("page.slug", "hello-again");

    app.delete(format!("{base}/wiki/hello-again"))
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.delete(format!("{base}/wiki/hello-again"))
        .acting_as(&alice)
        .await
        .assert_redirect();
    app.get(format!("{base}/wiki/hello-again")).await.assert_not_found();
    app.get(format!("{base}/wiki"))
        .await
        .assert_inertia()
        .has_count("pages", 1);

    Ok(())
}

#[laravel::test]
async fn archived_repositories_reject_wiki_writes(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let mut repository = repository(&alice, "forge").await?;
    let base = format!("/{}/forge", alice.username);
    let now: Timestamp = laravel::now().into();
    update!(repository { archived_at: Some(now) }).await?;

    app.post(format!("{base}/wiki"))
        .acting_as(&alice)
        .form([("title", "Late page"), ("body", "nope")])
        .await
        .assert_forbidden();
    app.get(format!("{base}/wiki/new"))
        .acting_as(&alice)
        .await
        .assert_forbidden();
    // Reading still works.
    app.get(format!("{base}/wiki"))
        .await
        .assert_inertia()
        .has_count("pages", 0);

    Ok(())
}
