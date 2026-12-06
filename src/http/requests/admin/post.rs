use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};
use serde_json::Value;

use crate::accounts::User;
use crate::blog::{Category, Media, Post, PostData, PostStatus};

/// The post editor form, sent as JSON with the TipTap document in `content`.
///
/// `published_at` arrives as an RFC 3339 timestamp; the editor converts the author's local time.
/// Leaving it out keeps the current publish time, and `null` publishes a public post now.
#[laravel::input]
pub struct PostRequest {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(255), alpha_dash)]
    slug: Option<String>,
    #[validate(max_length(5000))]
    excerpt: Option<String>,
    content: Option<Value>,
    #[validate(exists(Category::id))]
    category_id: Option<u64>,
    #[validate(exists(User::id))]
    author_id: Option<u64>,
    #[validate(exists(Media::id))]
    featured_image_id: Option<u64>,
    #[validate(exists(Media::id))]
    og_image_id: Option<u64>,
    #[validate(required)]
    status: PostStatus,
    published_at: Sometimes<Option<Timestamp>>,
    #[validate(max_length(255))]
    seo_title: Option<String>,
    #[validate(max_length(5000))]
    seo_description: Option<String>,
    #[validate(url, max_length(2048))]
    canonical_url: Option<String>,
    #[validate(max_length(255))]
    og_title: Option<String>,
    #[validate(max_length(5000))]
    og_description: Option<String>,
    noindex: Option<bool>,
}

impl ValidatesRequest for PostRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut unique = Rule::unique(Post::slug);

        if let Some(id) = request.route("post").and_then(|id| id.parse::<u64>().ok()) {
            unique = unique.ignore(id);
        }

        Ok(rules.field("slug", [unique]))
    }
}

impl From<PostRequest> for PostData {
    fn from(request: PostRequest) -> Self {
        PostData {
            title: request.title,
            slug: request.slug,
            excerpt: request.excerpt,
            content: request.content.filter(Value::is_object),
            category_id: request.category_id,
            author_id: request.author_id,
            featured_image_id: request.featured_image_id,
            og_image_id: request.og_image_id,
            status: request.status,
            published_at: request.published_at.present().cloned(),
            seo_title: request.seo_title,
            seo_description: request.seo_description,
            canonical_url: request.canonical_url,
            og_title: request.og_title,
            og_description: request.og_description,
            noindex: request.noindex.unwrap_or(false),
        }
    }
}
