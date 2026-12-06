use laravel::cache;
use laravel::db;
use laravel::prelude::*;

use super::SLUG_LOCK;
use crate::blog::actions::redirects;
use crate::blog::{Post, PostData, cache as blogCache};

/// Updates a post. A public post keeps its slug unless the editor changes it, and a changed
/// public slug redirects the old URL to the new one.
pub async fn updatePost(mut post: Post, data: PostData) -> laravel::Result<Post> {
    let previousPath = post.publicPath();
    let wasPublic = post.status.isPublic();

    let (status, publishedAt) =
        Post::resolvePublication(data.status, data.published_at, post.published_at, laravel::now().into());
    let content = data.content.clone().unwrap_or_else(|| post.content.clone());
    let authorId = data.author_id.unwrap_or(post.user_id);

    let post = cache::lock(SLUG_LOCK, 10.seconds())?
        .block(5.seconds())
        .get(async || {
            let slug = match data.slug.as_deref() {
                Some(slug) => Post::uniqueSlug(slug, Some(post.id)).await?,
                None if post.isSlugLocked() => post.slug.clone(),
                None => Post::uniqueSlug(&data.title, Some(post.id)).await?,
            };

            // The slug and the redirect from the old URL are saved together or not at all.
            db::transaction(async |_| {
                post.update()
                    .user_id(authorId)
                    .category_id(data.category_id)
                    .title(&data.title)
                    .slug(slug)
                    .excerpt(data.excerpt.clone())
                    .content(content.clone())
                    .featured_image_id(data.featured_image_id)
                    .og_image_id(data.og_image_id)
                    .status(status)
                    .published_at(publishedAt)
                    .seo_title(data.seo_title.clone())
                    .seo_description(data.seo_description.clone())
                    .canonical_url(data.canonical_url.clone())
                    .og_title(data.og_title.clone())
                    .og_description(data.og_description.clone())
                    .noindex(data.noindex)
                    .await?;

                if wasPublic && post.publicPath() != previousPath {
                    redirects::syncSlugRedirect(&previousPath, &post.publicPath()).await?;
                }

                Ok(post.clone())
            })
            .await
        })
        .await?;

    blogCache::flush().await?;

    Ok(post)
}
