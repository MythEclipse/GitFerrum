use laravel::rate_limit::TooManyAttempts;
use laravel::testing::prelude::*;

#[laravel::test]
async fn login_and_register_share_a_per_client_auth_throttle(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let ip = [203, 0, 113, 7];
    let login = [("email", "nobody@example.com"), ("password", "not-the-password")];
    for _ in 0..10 {
        app.post("/login").with_ip(ip).form(login).await;
    }

    app.post("/login")
        .with_ip(ip)
        .form(login)
        .await
        .assert_status(429)
        .assert_header("x-ratelimit-remaining", "0")
        .assert_error::<TooManyAttempts>();
    // Registration shares the `auth` bucket with login.
    app.post("/register")
        .with_ip(ip)
        .form([
            ("name", "Throttled Person"),
            ("username", "throttled"),
            ("email", "throttled@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_status(429);

    // Another client still reaches the login handler.
    app.post("/login")
        .with_ip([203, 0, 113, 8])
        .from("/login")
        .form(login)
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn the_api_and_git_http_endpoints_are_throttled(app: Application) {
    app.freeze_time();
    let api_ip = [203, 0, 113, 20];
    for _ in 0..60 {
        app.get("/api/user").with_ip(api_ip).await;
    }
    app.get("/api/user")
        .with_ip(api_ip)
        .await
        .assert_status(429)
        .assert_header("x-ratelimit-remaining", "0")
        .assert_error::<TooManyAttempts>();
    app.get("/api/user")
        .with_ip([203, 0, 113, 21])
        .await
        .assert_unauthorized();

    let git_ip = [203, 0, 113, 22];
    let path = "/somebody/missing.git/info/refs?service=git-upload-pack";
    for _ in 0..120 {
        app.get(path).with_ip(git_ip).await;
    }
    app.get(path)
        .with_ip(git_ip)
        .await
        .assert_status(429)
        .assert_error::<TooManyAttempts>();
    // The git bucket is per client too.
    app.get(path).with_ip([203, 0, 113, 23]).await.assert_not_found();
}

#[laravel::test]
async fn login_throttles_an_ipv6_client_network_together(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let email_field = "email";
    let password_field = "password";
    let login = [
        (email_field, "nobody@example.com"),
        (password_field, "not-the-password"),
    ];
    let first = std::net::Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1);
    let second = std::net::Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 2);

    for i in 0..5 {
        app.post("/login")
            .with_ip(if i % 2 == 0 { first } else { second })
            .form(login)
            .await;
    }

    app.post("/login").with_ip(second).form(login).await.assert_status(429);

    Ok(())
}
