use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::accounts::User;
use crate::blog::{Category, Media};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Scheduled,
    Published,
    Archived,
}

impl PostStatus {
    pub const ALL: [PostStatus; 4] = [
        PostStatus::Draft,
        PostStatus::Scheduled,
        PostStatus::Published,
        PostStatus::Archived,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PostStatus::Draft => "Draft",
            PostStatus::Scheduled => "Scheduled",
            PostStatus::Published => "Published",
            PostStatus::Archived => "Archived",
        }
    }

    /// Published and scheduled posts go live once `published_at` passes.
    pub fn is_public(self) -> bool {
        matches!(self, PostStatus::Published | PostStatus::Scheduled)
    }
}

#[model]
pub struct Post {
    pub id: u64,
    pub user_id: u64,
    pub category_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: Value,
    pub featured_image_id: Option<u64>,
    pub og_image_id: Option<u64>,
    #[default]
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub canonical_url: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    #[default]
    pub noindex: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to]
    pub featured_image: BelongsTo<Option<Media>>,
    #[belongs_to]
    pub og_image: BelongsTo<Option<Media>>,
}

impl Post {
    /// Posts readers may see: published or scheduled with a past `published_at`.
    pub fn publicly_visible() -> Condition {
        Post::status.is_in([PostStatus::Published, PostStatus::Scheduled])
            & Post::published_at.is_not_null()
            & Post::published_at.le(laravel::now())
    }

    pub fn is_publicly_visible(&self) -> bool {
        self.status.is_public()
            && self
                .published_at
                .is_some_and(|published_at| published_at <= laravel::now().into())
    }

    /// Public posts keep their URL unless the editor changes the slug explicitly.
    pub fn is_slug_locked(&self) -> bool {
        self.status.is_public()
    }

    pub fn public_path(&self) -> String {
        format!("/blog/{}", self.slug)
    }

    pub fn empty_document() -> Value {
        json!({ "type": "doc", "content": [] })
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        let title = fake.sentence();

        create!(Post {
            author: User::factory(),
            slug: format!(
                "{}-{}",
                title.ascii().slug(),
                fake.unique().alphanumeric(6).to_lowercase()
            ),
            excerpt: Some(fake.sentence()),
            content: json!({
                "type": "doc",
                "content": [{
                    "type": "paragraph",
                    "content": [{ "type": "text", "text": fake.paragraph() }],
                }],
            }),
            title,
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| {
            post.status(PostStatus::Published)
                .published_at(laravel::now() - 1.hour())
        })
    }

    pub fn scheduled(self) -> Self {
        self.state(|post, _| {
            post.status(PostStatus::Scheduled)
                .published_at(laravel::now() + 1.day())
        })
    }
}
