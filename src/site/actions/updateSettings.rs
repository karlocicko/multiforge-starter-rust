use crate::blog::cache;
use crate::site::SiteSettings;

/// Saves the site settings and refreshes every cached blog page that shows them.
pub async fn updateSettings(settings: SiteSettings) -> laravel::Result<()> {
    settings.save().await?;

    cache::flush().await
}
