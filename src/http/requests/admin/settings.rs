use crate::blog::Media;
use crate::site::{SiteSettings, SocialLinks};

/// The site settings form.
#[laravel::input]
#[validate(authenticated)]
pub struct SettingsRequest {
    #[validate(required, max_length(255))]
    site_name: String,
    #[validate(max_length(5000))]
    site_description: Option<String>,
    #[validate(max_length(255))]
    default_seo_title: Option<String>,
    #[validate(max_length(5000))]
    default_seo_description: Option<String>,
    #[validate(exists(Media::id))]
    default_og_image_id: Option<u64>,
    #[validate(max_length(255))]
    publisher_name: Option<String>,
    #[validate(exists(Media::id))]
    logo_media_id: Option<u64>,
    social_links: Option<SocialLinksInput>,
    #[validate(required, min_value(1), max_value(100))]
    posts_per_page: u64,
}

/// The profile links shown in the site footer and structured data.
#[laravel::input]
pub struct SocialLinksInput {
    #[validate(url, max_length(2048))]
    twitter: Option<String>,
    #[validate(url, max_length(2048))]
    facebook: Option<String>,
    #[validate(url, max_length(2048))]
    linkedin: Option<String>,
    #[validate(url, max_length(2048))]
    instagram: Option<String>,
    #[validate(url, max_length(2048))]
    github: Option<String>,
}

impl From<SettingsRequest> for SiteSettings {
    fn from(request: SettingsRequest) -> Self {
        let links = request.social_links;

        SiteSettings {
            site_name: request.site_name,
            site_description: request.site_description.unwrap_or_default(),
            default_seo_title: request.default_seo_title,
            default_seo_description: request.default_seo_description,
            default_og_image_id: request.default_og_image_id,
            publisher_name: request.publisher_name,
            logo_media_id: request.logo_media_id,
            social_links: links.map_or_else(SocialLinks::default, |links| SocialLinks {
                twitter: links.twitter,
                facebook: links.facebook,
                linkedin: links.linkedin,
                instagram: links.instagram,
                github: links.github,
            }),
            posts_per_page: request.posts_per_page,
        }
    }
}
