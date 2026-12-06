use laravel::cache;
use laravel::model::create;
use laravel::prelude::*;

use super::SLUG_LOCK;
use crate::accounts::User;
use crate::blog::{Post, PostData, cache as blogCache};

/// Creates a post written by the chosen author, or by `editor` when none is chosen.
pub async fn createPost(editor: &User, data: PostData) -> laravel::Result<Post> {
    let (status, publishedAt) = Post::resolvePublication(data.status, data.published_at, None, laravel::now().into());

    let post = cache::lock(SLUG_LOCK, 10.seconds())?
        .block(5.seconds())
        .get(async || {
            let slug = Post::uniqueSlug(data.slug.as_deref().unwrap_or(&data.title), None).await?;

            create!(Post {
                user_id: data.author_id.unwrap_or(editor.id),
                category_id: data.category_id,
                title: &data.title,
                slug,
                excerpt: data.excerpt.clone(),
                content: data.content.clone().unwrap_or_else(Post::emptyDocument),
                featured_image_id: data.featured_image_id,
                og_image_id: data.og_image_id,
                status,
                published_at: publishedAt,
                seo_title: data.seo_title.clone(),
                seo_description: data.seo_description.clone(),
                canonical_url: data.canonical_url.clone(),
                og_title: data.og_title.clone(),
                og_description: data.og_description.clone(),
                noindex: data.noindex,
            })
            .await
        })
        .await?;

    blogCache::flush().await?;

    Ok(post)
}
