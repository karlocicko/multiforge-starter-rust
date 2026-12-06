//! The public blog: post lists, posts, category and author archives, robots.txt, and the sitemap.

use laravel::db::Condition;
use laravel::head::schema::Thing;
use laravel::head::{self, Head, OgImage, OgType, TwitterCard};
use laravel::http::header;
use laravel::inertia::{self, Page};
use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use laravel::url;
use serde_json::{Value, json};

use crate::accounts::User;
use crate::blog::cache::{self, BlogCacheKey};
use crate::blog::{Category, Post};
use crate::http::viewModels::blog::{
    AuthorProfile, BlogAuthorPage, BlogCategoryPage, BlogIndexPage, BlogPostPage, CachedPostPage, CategoryHeader,
    PostCard, PostDetail,
};
use crate::site::SiteSettings;

/// Deep pages are rarely read and would fill the cache, so lists stop at page 500.
const MAX_PAGE: u64 = 500;

pub async fn index() -> laravel::Result<Page> {
    let settings = SiteSettings::load().await?;
    let page = currentPage();

    let posts = cachedPosts(BlogCacheKey::Index { page }, &settings, page, None).await?;

    head::merge(
        Head::new()
            .title(settings.default_seo_title.clone().unwrap_or_else(|| "Blog".to_owned()))
            .description(
                settings
                    .default_seo_description
                    .clone()
                    .unwrap_or_else(|| settings.siteDescription().to_owned()),
            )
            .canonical_url(url::to("/blog")),
    );

    Ok(inertia::render("blog/Index", BlogIndexPage { posts }))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let post = Post::query()
        .with((Post::author, Post::category, Post::featured_image, Post::og_image))
        .filter(Post::publiclyVisible())
        .filter(Post::slug.eq(&slug))
        .first()
        .await?
        .or_abort(404)?;

    applyPostSeo(&post, false).await?;

    Ok(inertia::render(
        "blog/Show",
        BlogPostPage {
            post: PostDetail::new(&post, false).await?,
        },
    ))
}

pub async fn category(category: Category) -> laravel::Result<Page> {
    let settings = SiteSettings::load().await?;
    let page = currentPage();
    let key = BlogCacheKey::Category {
        slug: &category.slug,
        page,
    };

    let posts = cachedPosts(key, &settings, page, Some(Post::category_id.eq(category.id))).await?;

    head::merge(
        Head::new()
            .title(category.seo_title.clone().unwrap_or_else(|| category.name.clone()))
            .description(
                category
                    .seo_description
                    .clone()
                    .or_else(|| category.description.clone())
                    .unwrap_or_default(),
            )
            .canonical_url(url::to(&category.publicPath())),
    );

    Ok(inertia::render(
        "blog/Category",
        BlogCategoryPage {
            category: CategoryHeader::from(&category),
            posts,
        },
    ))
}

pub async fn author(Params(slug): Params<String>) -> laravel::Result<Page> {
    let author = User::query()
        .filter(User::slug.eq(&slug))
        .first()
        .await?
        .or_abort(404)?;

    let hasPublicPosts = Post::query()
        .filter(Post::publiclyVisible())
        .filter(Post::user_id.eq(author.id))
        .exists()
        .await?;

    if !hasPublicPosts {
        return Err(laravel::abort(404));
    }

    let settings = SiteSettings::load().await?;
    let page = currentPage();
    let key = BlogCacheKey::Author { slug: &slug, page };
    let posts = cachedPosts(key, &settings, page, Some(Post::user_id.eq(author.id))).await?;

    let canonical = url::to(&author.publicPath());
    let description = author
        .bio
        .clone()
        .unwrap_or_else(|| format!("Articles by {}", author.name));

    head::merge(
        Head::new()
            .title(&author.name)
            .description(&description)
            .canonical_url(&canonical)
            .og_type(OgType::Profile)
            .og_title(&author.name)
            .og_site_name(settings.siteName())
            .twitter_card(TwitterCard::Summary)
            .schema(
                Thing::new("ProfilePage")
                    .set("url", &canonical)
                    .set("name", &author.name)
                    .set("description", &description)
                    .set("mainEntity", personSchema(&author, &canonical)),
            ),
    );

    Ok(inertia::render(
        "blog/Author",
        BlogAuthorPage {
            author: AuthorProfile::from(&author),
            posts,
        },
    ))
}

pub async fn robots() -> Response {
    let body = [
        "User-agent: *",
        "Allow: /",
        "Disallow: /admin",
        "Disallow: /settings",
        "Disallow: /login",
        "",
        &format!("Sitemap: {}", url::to("/sitemap.xml")),
        "",
    ]
    .join("\n");

    ([(header::CONTENT_TYPE, "text/plain; charset=UTF-8")], body).into_response()
}

pub async fn sitemap() -> laravel::Result<Response> {
    let xml: String = cache::remember(BlogCacheKey::Sitemap, sitemapXml).await?;

    Ok(([(header::CONTENT_TYPE, "application/xml; charset=UTF-8")], xml).into_response())
}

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
fn personSchema(author: &User, profileUrl: &str) -> Value {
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

fn currentPage() -> u64 {
    pagination::current_page().clamp(1, MAX_PAGE)
}

/// A cached page of public posts, newest first, narrowed by `scope`.
async fn cachedPosts(
    key: BlogCacheKey<'_>,
    settings: &SiteSettings,
    page: u64,
    scope: Option<Condition>,
) -> laravel::Result<Paginator<PostCard>> {
    let perPage = settings.postsPerPage();

    let cached: CachedPostPage = cache::remember(key, async || {
        let result: Paginator<Post> = Post::query()
            .with(PostCard::relations())
            .filter(scope)
            .filter(Post::publiclyVisible())
            .order_by(Post::published_at.desc())
            .order_by(Post::id.desc())
            .paginate(perPage)
            .page(page)
            .await?;
        let total = result.total();

        Ok(CachedPostPage {
            posts: PostCard::many(result.items()).await?,
            total,
        })
    })
    .await?;

    // A page past the last one (a stale or edited link) is not an empty archive.
    if page > 1 && cached.posts.is_empty() {
        return Err(laravel::abort(404));
    }

    Ok(Paginator::new(cached.posts, cached.total, perPage, page))
}

async fn sitemapXml() -> laravel::Result<String> {
    let mut entries = vec![(url::to("/blog"), None, "daily", "0.8")];

    let posts = Post::query()
        .filter(Post::publiclyVisible())
        .order_by(Post::published_at.desc())
        .get()
        .await?;

    for post in &posts {
        entries.push((
            url::to(&post.publicPath()),
            Some(post.updated_at.to_string()),
            "weekly",
            "0.7",
        ));
    }

    let mut categoryIds: Vec<u64> = posts.iter().filter_map(|post| post.category_id).collect();
    categoryIds.sort_unstable();
    categoryIds.dedup();

    let categories = Category::query()
        .filter(Category::id.is_in(categoryIds))
        .order_by(Category::name.asc())
        .get()
        .await?;

    for category in &categories {
        entries.push((url::to(&category.publicPath()), None, "weekly", "0.6"));
    }

    let mut authorIds: Vec<u64> = posts.iter().map(|post| post.user_id).collect();
    authorIds.sort_unstable();
    authorIds.dedup();

    let authors = User::query()
        .filter(User::id.is_in(authorIds))
        .filter(User::slug.is_not_null())
        .order_by(User::name.asc())
        .get()
        .await?;

    for author in &authors {
        entries.push((url::to(&author.publicPath()), None, "weekly", "0.5"));
    }

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );

    for (location, lastModified, frequency, priority) in entries {
        xml.push_str("  <url>\n");
        xml.push_str(&format!("    <loc>{}</loc>\n", escapeXml(&location)));

        if let Some(lastModified) = lastModified {
            xml.push_str(&format!("    <lastmod>{lastModified}</lastmod>\n"));
        }

        xml.push_str(&format!("    <changefreq>{frequency}</changefreq>\n"));
        xml.push_str(&format!("    <priority>{priority}</priority>\n"));
        xml.push_str("  </url>\n");
    }

    xml.push_str("</urlset>\n");

    Ok(xml)
}

fn escapeXml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
