//! The XML sitemap of the public blog.

use laravel::url;

use crate::accounts::User;
use crate::blog::{Category, Post};

/// The sitemap of the blog index, every indexable public post, and the categories and authors with public posts.
pub async fn sitemapXml() -> laravel::Result<String> {
    let mut entries = vec![(url::to("/blog"), None, "daily", "0.8")];

    let posts = Post::query()
        .filter(Post::publiclyVisible())
        .order_by(Post::published_at.desc())
        .get()
        .await?;

    // A noindex post stays out of search results, but still makes its category and author public.
    for post in posts.iter().filter(|post| !post.noindex) {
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
