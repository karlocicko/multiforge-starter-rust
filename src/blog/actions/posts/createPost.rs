use laravel::model::create;

use crate::accounts::User;
use crate::blog::{Post, PostData, cache};

/// Creates a post written by the chosen author, or by `editor` when none is chosen.
pub async fn createPost(editor: &User, data: PostData) -> laravel::Result<Post> {
    let slug = Post::uniqueSlug(data.slug.as_deref().unwrap_or(&data.title), None).await?;
    let (status, publishedAt) = Post::resolvePublication(data.status, data.published_at, None, laravel::now().into());

    let post = create!(Post {
        user_id: data.author_id.unwrap_or(editor.id),
        category_id: data.category_id,
        title: &data.title,
        slug,
        excerpt: data.excerpt,
        content: data.content.unwrap_or_else(Post::emptyDocument),
        featured_image_id: data.featured_image_id,
        og_image_id: data.og_image_id,
        status,
        published_at: publishedAt,
        seo_title: data.seo_title,
        seo_description: data.seo_description,
        canonical_url: data.canonical_url,
        og_title: data.og_title,
        og_description: data.og_description,
        noindex: data.noindex,
    })
    .await?;

    cache::flush().await?;

    Ok(post)
}
