use app::accounts::User;
use app::blog::Media;
use app::site::SiteSettings;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn savingSettingsUpdatesTheSharedSiteName(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/admin/settings")
        .acting_as(&user)
        .form([
            ("site_name", "Forge Notes"),
            ("posts_per_page", "5"),
            ("social_links[github]", "https://github.com/multiforge"),
        ])
        .await
        .assert_redirect_to("/admin/settings");

    let settings = SiteSettings::load().await?;
    assert_eq!(settings.siteName(), "Forge Notes");
    assert_eq!(settings.postsPerPage(), 5);
    assert_eq!(
        settings.social_links.github.as_deref(),
        Some("https://github.com/multiforge")
    );

    app.get("/admin/settings")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/settings/Edit")
        .equals("name", "Forge Notes")
        .equals("settings.posts_per_page", 5);

    Ok(())
}

#[laravel::test]
async fn invalidSettingsAreRejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/admin/settings")
        .acting_as(&user)
        .from("/admin/settings")
        .form([
            ("site_name", ""),
            ("posts_per_page", "500"),
            ("social_links[github]", "not a url"),
        ])
        .await
        .assert_redirect_back_with_errors(&["site_name", "posts_per_page", "social_links.github"]);

    Ok(())
}

#[laravel::test]
async fn theDefaultOgImageCannotBeDeleted(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;
    let image = Media::factory().create().await?;
    let id = image.id.to_string();

    app.put("/admin/settings")
        .acting_as(&user)
        .form([
            ("site_name", "Blog"),
            ("posts_per_page", "10"),
            ("default_og_image_id", id.as_str()),
        ])
        .await
        .assert_redirect_to("/admin/settings");

    app.delete(format!("/admin/media/{}", image.id))
        .acting_as(&user)
        .from("/admin/media")
        .await
        .assert_redirect_back_with_errors(&["media"]);

    Ok(())
}
