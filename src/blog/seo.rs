//! The search and social metadata of blog pages.

use laravel::head::schema::Thing;
use laravel::head::{self, Head, OgImage, OgType, TwitterCard};
use laravel::url;
use serde_json::{Value, json};

use crate::accounts::User;
use crate::blog::Post;
use crate::site::SiteSettings;

/// Sets the title, description, social tags, robots, and `BlogPosting` schema of a post page.
pub async fn applyPostSeo(post: &Post, isPreview: bool) -> laravel::Result<()> {
    let settings = SiteSettings::load().await?;

    let title = post.seo_title.clone().unwrap_or_else(|| post.title.clone());
    let description = post
        .seo_description
        .clone()
        .or_else(|| post.excerpt.clone())
        .unwrap_or_else(|| post.title.clone());
    let canonical = post
        .canonical_url
        .clone()
        .unwrap_or_else(|| url::to(&post.publicPath()));

    let defaultOgImage = settings.defaultOgImage().await?;
    let image = post
        .og_image
        .as_ref()
        .or(post.featured_image.as_ref())
        .or(defaultOgImage.as_ref());

    let mut head = Head::new()
        .title(&title)
        .description(&description)
        .canonical_url(&canonical)
        .og_type(OgType::Article)
        .og_title(post.og_title.clone().unwrap_or_else(|| title.clone()))
        .og_description(post.og_description.clone().unwrap_or_else(|| description.clone()))
        .og_site_name(settings.siteName())
        .twitter_card(TwitterCard::SummaryLargeImage);

    let imageUrl = match image {
        Some(image) => Some(image.url(Some("og")).await?),
        None => None,
    };

    if let (Some(image), Some(imageUrl)) = (image, &imageUrl) {
        head = head.og_image(
            OgImage::new(imageUrl)
                .alt(image.alt_text.clone().unwrap_or_else(|| post.title.clone()))
                .size(1200, 630),
        );
    }

    if isPreview || post.noindex || !post.isPubliclyVisible() {
        head = head.hidden_from_robots();
    }

    let author = &*post.author;
    let mut publisher = json!({
        "@type": "Organization",
        "name": settings.publisherName(),
    });

    if let Some(logo) = settings.logo().await? {
        publisher["logo"] = json!({ "@type": "ImageObject", "url": logo.url(None).await? });
    }

    let mut schema = Thing::new("BlogPosting")
        .set("headline", &title)
        .set("description", &description)
        .set("mainEntityOfPage", &canonical)
        .set("url", &canonical)
        .set("author", personSchema(author, &url::to(&author.publicPath())))
        .set("publisher", publisher)
        .set("dateModified", post.updated_at.to_string());

    if let Some(publishedAt) = post.published_at {
        schema = schema.set("datePublished", publishedAt.to_string());
    }

    if let Some(imageUrl) = imageUrl {
        schema = schema.set("image", [imageUrl]);
    }

    head::merge(head.schema(schema));

    Ok(())
}

/// The `Person` schema of an author, linking their profile pages with `sameAs`.
pub fn personSchema(author: &User, profileUrl: &str) -> Value {
    let mut person = json!({ "@type": "Person", "name": author.name });

    if author.slug.is_some() {
        person["@id"] = json!(format!("{profileUrl}#person"));
        person["url"] = json!(profileUrl);
    }

    if let Some(bio) = &author.bio {
        person["description"] = json!(bio);
    }

    let sameAs = author.sameAsUrls();

    if !sameAs.is_empty() {
        person["sameAs"] = json!(sameAs);
    }

    person
}
