use app::blog::{Category, Media, Post, PostStatus};
use app::site::SiteSettings;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_live_published_and_scheduled_posts_are_public(_app: Application) -> laravel::Result<()> {
    let published = Post::factory().published().create().await?;
    let scheduled = Post::factory().scheduled().create().await?;
    let draft = Post::factory().create().await?;
    let past_scheduled = Post::factory()
        .state(|post, _| {
            post.status(PostStatus::Scheduled)
                .published_at(laravel::now() - 1.minute())
        })
        .create()
        .await?;

    let visible: Vec<u64> = Post::query()
        .filter(Post::publicly_visible())
        .order_by(Post::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|post| post.id)
        .collect();

    assert_eq!(visible, vec![published.id, past_scheduled.id]);
    assert!(published.is_publicly_visible());
    assert!(!scheduled.is_publicly_visible());
    assert!(!draft.is_publicly_visible());
    assert_eq!(draft.status, PostStatus::Draft);

    Ok(())
}

#[laravel::test]
async fn posts_load_their_author_category_and_images(_app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let image = Media::factory().create().await?;
    let post = Post::factory()
        .for_(Post::category, &category)
        .for_(Post::featured_image, &image)
        .create()
        .await?;

    let post = Post::query()
        .with((Post::author, Post::category, Post::featured_image, Post::og_image))
        .find_or_fail(post.id)
        .await?;

    assert_eq!(post.author.id, post.user_id);
    assert_eq!(post.category.as_ref().map(|c| c.id), Some(category.id));
    assert_eq!(post.featured_image.as_ref().map(|m| m.id), Some(image.id));
    assert!(post.og_image.is_none());

    Ok(())
}

#[laravel::test]
async fn media_variant_urls_sit_next_to_the_original(_app: Application) -> laravel::Result<()> {
    let media = Media::factory()
        .state(|media, _| media.path("media/abc/original.webp"))
        .create()
        .await?;

    let resource = media.resource().await?;

    assert!(resource.url.ends_with("/storage/media/abc/original.webp"));
    assert!(resource.variants.card.ends_with("/storage/media/abc/card.webp"));
    assert!(resource.variants.og.ends_with("/storage/media/abc/og.webp"));

    Ok(())
}

#[laravel::test]
async fn settings_round_trip_through_the_database(_app: Application) -> laravel::Result<()> {
    assert_eq!(SiteSettings::load().await?, SiteSettings::default());

    let mut settings = SiteSettings::load().await?;
    settings.site_name = "Forge Notes".into();
    settings.posts_per_page = 6;
    settings.social_links.github = Some("https://github.com/multiforge".into());
    settings.save().await?;

    let reloaded = SiteSettings::load().await?;

    assert_eq!(reloaded, settings);
    assert_eq!(reloaded.publisher_name(), "Forge Notes");

    Ok(())
}
