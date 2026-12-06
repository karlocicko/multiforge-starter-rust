use laravel::db;
use laravel::storage;
use laravel::validation::invalid;

use crate::blog::{Media, Post};
use crate::site::SiteSettings;

/// Deletes an image and its variants, unless a post or the site settings still use it.
pub async fn deleteMedia(media: Media) -> laravel::Result<()> {
    if isInUse(&media).await? {
        invalid!(media => "This media file is still used by a post or site settings and cannot be deleted.");
    }

    let disk = storage::disk(&media.disk)?;

    match media.directory() {
        "" => disk.delete(&media.path).await?,
        directory => disk.delete_directory(directory).await?,
    }

    media.delete().await?;

    Ok(())
}

/// Whether a post links the image as featured or OG image, embeds it in its content,
/// or the site settings use it as logo or default OG image.
async fn isInUse(media: &Media) -> laravel::Result<bool> {
    let settings = SiteSettings::load().await?;

    if [settings.logo_media_id, settings.default_og_image_id].contains(&Some(media.id)) {
        return Ok(true);
    }

    let id = i64::try_from(media.id)?;
    let articleUrl = media.url(Some("article")).await?;

    Post::query()
        .filter(
            Post::featured_image_id.eq(media.id)
                | Post::og_image_id.eq(media.id)
                | db::raw!(
                    "jsonb_path_exists(content, '$.** ? (@.mediaId == $id || @.src == $src)', \
                     jsonb_build_object('id', {id}::bigint, 'src', {articleUrl}::text))"
                ),
        )
        .exists()
        .await
}
