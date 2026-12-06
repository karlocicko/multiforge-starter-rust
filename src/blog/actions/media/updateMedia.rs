use crate::blog::{Media, MediaChanges, cache};

/// Updates the alt text and caption that were sent, keeping the other one as is.
pub async fn updateMedia(mut media: Media, changes: MediaChanges) -> laravel::Result<Media> {
    let altText = changes.alt_text.unwrap_or_else(|| media.alt_text.clone());
    let caption = changes.caption.unwrap_or_else(|| media.caption.clone());

    media.update().alt_text(altText).caption(caption).await?;

    cache::flush().await?;

    Ok(media)
}
