use app::accounts::User;
use app::blog::{Media, Post};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn uploadingStoresTheOriginalAndResizedWebpVariants(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    let response = app
        .post("/admin/media")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("Hero Shot.png", 1600, 900))
        .form([("alt_text", "A hero shot")])
        .await;

    response
        .assert_ok()
        .assert_json_path("media.width", 1600)
        .assert_json_path("media.height", 900)
        .assert_json_path("media.alt_text", "A hero shot")
        .assert_json_path("media.original_filename", "Hero Shot.png");

    let media = Media::query().first().await?.expect("media was created");
    assert_eq!(media.mime_type, "image/webp");

    let dimensions = async |variant: &str| -> laravel::Result<(u32, u32)> {
        let bytes = disk.get(&media.variantPath(Some(variant))).await?;
        let image = image::load_from_memory(&bytes)?;

        Ok((image.width(), image.height()))
    };

    assert_eq!(dimensions("original").await?, (1600, 900));
    assert_eq!(dimensions("thumbnail").await?, (400, 225));
    assert_eq!(dimensions("card").await?, (800, 450));
    assert_eq!(dimensions("article").await?, (1400, 788));
    assert_eq!(dimensions("og").await?, (1200, 630));

    Ok(())
}

#[laravel::test]
async fn smallImagesAreNotUpscaled(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/media")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("icon.png", 300, 200))
        .await
        .assert_ok();

    let media = Media::query().first().await?.expect("media was created");
    let card = image::load_from_memory(&disk.get(&media.variantPath(Some("card"))).await?)?;

    assert_eq!((card.width(), card.height()), (300, 200));

    Ok(())
}

#[laravel::test]
async fn onlyImagesCanBeUploaded(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/media")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(b"not an image".to_vec(), "notes.png"))
        .await
        .assert_invalid(&["file"]);

    assert_eq!(Media::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn theIndexSearchesFilenamesAndAltText(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;
    Media::factory()
        .state(|m, _| m.original_filename("beach.jpg"))
        .create()
        .await?;
    Media::factory()
        .state(|m, _| {
            m.original_filename("office.jpg")
                .alt_text(Some("Sunny beach".to_owned()))
        })
        .create()
        .await?;
    Media::factory()
        .state(|m, _| m.original_filename("mountain.jpg"))
        .create()
        .await?;

    app.get("/admin/media?search=beach")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/media/Index")
        .equals("media.total", 2)
        .equals("filters.search", "beach");

    Ok(())
}

#[laravel::test]
async fn updatingSavesTheAltTextAndCaption(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;
    let media = Media::factory().create().await?;

    app.patch(format!("/admin/media/{}", media.id))
        .acting_as(&user)
        .from("/admin/media")
        .form([("alt_text", "Team photo"), ("caption", "")])
        .await
        .assert_redirect_to("/admin/media");

    let media = media.fresh().await?.expect("media exists");
    assert_eq!(media.alt_text.as_deref(), Some("Team photo"));
    assert_eq!(media.caption, None);

    Ok(())
}

#[laravel::test]
async fn mediaUsedByAPostCannotBeDeleted(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;
    let featured = Media::factory().create().await?;
    let embedded = Media::factory().create().await?;
    let unrelated = Media::factory().create().await?;

    Post::factory()
        .state(move |p, _| p.featured_image_id(Some(featured.id)))
        .create()
        .await?;
    Post::factory()
        .state(move |p, _| {
            p.content(json!({
                "type": "doc",
                "content": [{ "type": "image", "attrs": { "mediaId": embedded.id, "src": "/x.webp" } }],
            }))
        })
        .create()
        .await?;

    for media in [&featured, &embedded] {
        app.delete(format!("/admin/media/{}", media.id))
            .acting_as(&user)
            .from("/admin/media")
            .await
            .assert_redirect_back_with_errors(&["media"]);

        assert!(media.fresh().await?.is_some());
    }

    app.delete(format!("/admin/media/{}", unrelated.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/media");

    assert!(unrelated.fresh().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn deletingRemovesEveryStoredVariant(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/media")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("photo.png", 900, 600))
        .await
        .assert_ok();

    let media = Media::query().first().await?.expect("media was created");
    assert!(disk.exists(&media.variantPath(Some("og"))).await?);

    app.delete(format!("/admin/media/{}", media.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/media");

    assert!(!disk.directory_exists(media.directory()).await?);

    Ok(())
}

#[laravel::test]
async fn aCorruptImageIsAFileValidationError(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend_from_slice(&[0; 64]);

    app.post("/admin/media")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(png, "broken.png"))
        .await
        .assert_invalid(&["file"]);

    Ok(())
}

#[laravel::test]
async fn extremeAspectRatiosStillGetAnOgCrop(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/media")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("tall.png", 1, 8000))
        .await
        .assert_ok();

    let media = Media::query().first().await?.expect("media was created");
    let og = image::load_from_memory(&disk.get(&media.variantPath(Some("og"))).await?)?;

    assert_eq!((og.width(), og.height()), (1200, 630));

    Ok(())
}
