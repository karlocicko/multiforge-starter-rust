use crate::blog::{Media, MediaData, cache};

/// Updates an image's alt text and caption.
pub async fn updateMedia(mut media: Media, data: MediaData) -> laravel::Result<Media> {
    media.update().alt_text(data.alt_text).caption(data.caption).await?;

    cache::flush().await?;

    Ok(media)
}
