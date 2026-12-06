use serde::Serialize;

use crate::blog::{Media, MediaResource};
use crate::site::SiteSettings;

/// `admin/settings/Edit`
#[derive(Serialize)]
pub struct SettingsEditPage {
    pub settings: SiteSettings,
    pub logo: Option<MediaResource>,
    pub default_og_image: Option<MediaResource>,
}

impl SettingsEditPage {
    pub async fn new(settings: SiteSettings) -> laravel::Result<Self> {
        Ok(SettingsEditPage {
            logo: Media::resourceOf(settings.logo().await?.as_ref()).await?,
            default_og_image: Media::resourceOf(settings.defaultOgImage().await?.as_ref()).await?,
            settings,
        })
    }
}
