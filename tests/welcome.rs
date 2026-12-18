use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn branding_assets_and_head_metadata_are_served(app: Application) {
    let html = app.get("/").await.assert_ok().text();
    for reference in [
        "/favicon.ico",
        "/favicon.svg",
        "/site.webmanifest",
        "/apple-touch-icon.png",
        "/og-image.png",
    ] {
        assert!(
            html.contains(reference),
            "expected welcome HTML to reference {reference}"
        );
    }

    for path in [
        "/favicon.ico",
        "/favicon.svg",
        "/favicon-16x16.png",
        "/favicon-32x32.png",
        "/apple-touch-icon.png",
        "/android-chrome-192x192.png",
        "/android-chrome-512x512.png",
        "/site.webmanifest",
        "/og-image.png",
        "/logo-mark.png",
        "/hero-forge.png",
    ] {
        app.get(path).await.assert_ok();
    }
}
