use crate::blog::{Post, cache};

/// Deletes a post; its images stay in the media library.
pub async fn deletePost(post: Post) -> laravel::Result<()> {
    post.delete().await?;

    cache::flush().await
}
