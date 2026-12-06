use laravel::cache;
use laravel::model::create;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::blog::Media;
use crate::site::Setting;

const CACHE_KEY: &str = "site.settings";
const DEFAULT_SITE_NAME: &str = "Multiforge";
const DEFAULT_SITE_DESCRIPTION: &str = "A clean blog powered by Multiforge.";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SocialLinks {
    pub twitter: Option<String>,
    pub facebook: Option<String>,
    pub linkedin: Option<String>,
    pub instagram: Option<String>,
    pub github: Option<String>,
}

/// Site-wide settings editable from the admin, with Multiforge defaults.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SiteSettings {
    pub site_name: String,
    pub site_description: String,
    pub default_seo_title: Option<String>,
    pub default_seo_description: Option<String>,
    pub default_og_image_id: Option<u64>,
    pub publisher_name: Option<String>,
    pub logo_media_id: Option<u64>,
    pub social_links: SocialLinks,
    pub posts_per_page: u64,
}

impl Default for SiteSettings {
    fn default() -> Self {
        Self {
            site_name: DEFAULT_SITE_NAME.to_owned(),
            site_description: DEFAULT_SITE_DESCRIPTION.to_owned(),
            default_seo_title: None,
            default_seo_description: None,
            default_og_image_id: None,
            publisher_name: None,
            logo_media_id: None,
            social_links: SocialLinks::default(),
            posts_per_page: 10,
        }
    }
}

impl SiteSettings {
    /// The stored settings over the defaults, cached until the next save.
    pub async fn load() -> laravel::Result<Self> {
        cache::remember(CACHE_KEY, 1.day(), async || {
            let stored = Setting::query().get().await?;
            let mut values = Map::new();

            for setting in stored {
                if let Some(value) = setting.value.filter(|value| !value.is_null()) {
                    values.insert(setting.key, value);
                }
            }

            Ok(Self::fromValues(values))
        })
        .await
    }

    /// Stores every setting in one transaction and clears the cache.
    pub async fn save(&self) -> laravel::Result<()> {
        let Value::Object(values) = json!(self) else {
            unreachable!("settings serialize to an object");
        };

        laravel::db::transaction(async |_| {
            for (key, value) in values {
                Setting::update_or_create(Setting::key.eq(&key), create!(Setting { value, .. })).await?;
            }

            Ok(())
        })
        .await?;

        cache::forget(CACHE_KEY).await?;

        Ok(())
    }

    /// Merges stored values over the defaults, ignoring values of the wrong shape.
    fn fromValues(values: Map<String, Value>) -> Self {
        let Value::Object(mut merged) = json!(Self::default()) else {
            unreachable!("settings serialize to an object");
        };

        for (key, value) in values {
            if merged.contains_key(&key) {
                let previous = merged.insert(key.clone(), value);

                if serde_json::from_value::<Self>(Value::Object(merged.clone())).is_err() {
                    merged.insert(key, previous.unwrap_or(Value::Null));
                }
            }
        }

        serde_json::from_value(Value::Object(merged)).unwrap_or_default()
    }

    /// The configured name, falling back to Multiforge for blank or stock "Laravel" names.
    pub fn siteName(&self) -> &str {
        match self.site_name.trim() {
            "" => DEFAULT_SITE_NAME,
            name if name.eq_ignore_ascii_case("laravel") => DEFAULT_SITE_NAME,
            name => name,
        }
    }

    pub fn siteDescription(&self) -> &str {
        match self.site_description.trim() {
            "" => DEFAULT_SITE_DESCRIPTION,
            description => description,
        }
    }

    pub fn publisherName(&self) -> &str {
        self.publisher_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| self.siteName())
    }

    pub fn postsPerPage(&self) -> u64 {
        self.posts_per_page.max(1)
    }

    pub async fn defaultOgImage(&self) -> laravel::Result<Option<Media>> {
        findMedia(self.default_og_image_id).await
    }

    pub async fn logo(&self) -> laravel::Result<Option<Media>> {
        findMedia(self.logo_media_id).await
    }

    /// Whether a media item is the logo or default social image.
    pub fn usesMedia(&self, media: &Media) -> bool {
        self.logo_media_id == Some(media.id) || self.default_og_image_id == Some(media.id)
    }
}

async fn findMedia(id: Option<u64>) -> laravel::Result<Option<Media>> {
    match id {
        Some(id) => Media::query().filter(Media::id.eq(id)).first().await,
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::SiteSettings;

    #[test]
    fn storedValuesOverrideDefaultsAndBadValuesAreIgnored() {
        let mut values = Map::new();
        values.insert("site_name".into(), json!("My blog"));
        values.insert("posts_per_page".into(), json!("lots"));
        values.insert("unknown".into(), json!(true));

        let settings = SiteSettings::fromValues(values);

        assert_eq!(settings.siteName(), "My blog");
        assert_eq!(settings.postsPerPage(), 10);
        assert_eq!(settings.siteDescription(), "A clean blog powered by Multiforge.");
    }

    #[test]
    fn stockLaravelNameFallsBackToMultiforge() {
        let settings = SiteSettings {
            site_name: " laravel ".into(),
            ..SiteSettings::default()
        };

        assert_eq!(settings.siteName(), "Multiforge");
        assert_eq!(settings.publisherName(), "Multiforge");
    }
}
