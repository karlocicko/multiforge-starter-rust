use crate::blog::actions::redirects;
use crate::blog::{Post, PostData, cache};

/// Updates a post. A public post keeps its slug unless the editor changes it, and a changed
/// public slug redirects the old URL to the new one.
pub async fn updatePost(mut post: Post, data: PostData) -> laravel::Result<Post> {
    let previousPath = post.publicPath();
    let wasPublic = post.status.isPublic();

    let slug = match data.slug.as_deref() {
        Some(slug) => Post::uniqueSlug(slug, Some(post.id)).await?,
        None if post.isSlugLocked() => post.slug.clone(),
        None => Post::uniqueSlug(&data.title, Some(post.id)).await?,
    };

    let (status, publishedAt) =
        Post::resolvePublication(data.status, data.published_at, post.published_at, laravel::now().into());
    let content = data.content.unwrap_or_else(|| post.content.clone());
    let authorId = data.author_id.unwrap_or(post.user_id);

    post.update()
        .user_id(authorId)
        .category_id(data.category_id)
        .title(&data.title)
        .slug(slug)
        .excerpt(data.excerpt)
        .content(content)
        .featured_image_id(data.featured_image_id)
        .og_image_id(data.og_image_id)
        .status(status)
        .published_at(publishedAt)
        .seo_title(data.seo_title)
        .seo_description(data.seo_description)
        .canonical_url(data.canonical_url)
        .og_title(data.og_title)
        .og_description(data.og_description)
        .noindex(data.noindex)
        .await?;

    if wasPublic && post.publicPath() != previousPath {
        redirects::syncSlugRedirect(&previousPath, &post.publicPath()).await?;
    }

    cache::flush().await?;

    Ok(post)
}
