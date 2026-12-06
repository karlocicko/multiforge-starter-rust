//! The public blog: post lists, posts, category and author archives, robots.txt, and the sitemap.

use laravel::db::Condition;
use laravel::head::schema::Thing;
use laravel::head::{self, Head, OgType, TwitterCard};
use laravel::http::header;
use laravel::inertia::{self, Page};
use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use laravel::url;

use crate::accounts::User;
use crate::blog::cache::{self, BlogCacheKey};
use crate::blog::seo::{applyPostSeo, personSchema};
use crate::blog::sitemap::sitemapXml;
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
