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
    pub fn isPublic(self) -> bool {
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
    pub fn publiclyVisible() -> Condition {
        Post::status.is_in([PostStatus::Published, PostStatus::Scheduled])
            & Post::published_at.is_not_null()
            & Post::published_at.le(laravel::now())
    }

    pub fn isPubliclyVisible(&self) -> bool {
        self.status.isPublic()
            && self
                .published_at
                .is_some_and(|publishedAt| publishedAt <= laravel::now().into())
    }

    /// Public posts keep their URL unless the editor changes the slug explicitly.
    pub fn isSlugLocked(&self) -> bool {
        self.status.isPublic()
    }

    pub fn publicPath(&self) -> String {
        format!("/blog/{}", self.slug)
    }

    pub fn emptyDocument() -> Value {
        json!({ "type": "doc", "content": [] })
    }

    /// A slug derived from `source` that no other post has, falling back to `post`.
    pub async fn uniqueSlug(source: &str, ignore: Option<u64>) -> laravel::Result<String> {
        let base = match source.ascii().slug() {
            slug if slug.is_empty() => "post".to_owned(),
            slug => slug,
        };

        let mut candidate = base.clone();
        let mut counter = 1;

        loop {
            let taken = Post::query()
                .filter(Post::slug.eq(&candidate))
                .filter(ignore.map(|id| Post::id.ne(id)))
                .exists()
                .await?;

            if !taken {
                return Ok(candidate);
            }

            candidate = format!("{base}-{counter}");
            counter += 1;
        }
    }

    /// The status and publish time to store for a requested status.
    ///
    /// `submitted` is `None` when the request left the time out, which keeps `existing`, and
    /// `Some(None)` when the editor cleared it. A public post without a publish time goes live
    /// now. A public post with a future time is scheduled, and one with a past time is published.
    /// Drafts and archived posts keep the time as is.
    pub fn resolvePublication(
        requested: PostStatus,
        submitted: Option<Option<Timestamp>>,
        existing: Option<Timestamp>,
        now: Timestamp,
    ) -> (PostStatus, Option<Timestamp>) {
        let publishedAt = submitted.unwrap_or(existing);

        if !requested.isPublic() {
            return (requested, publishedAt);
        }

        match publishedAt {
            Some(publishedAt) if publishedAt > now => (PostStatus::Scheduled, Some(publishedAt)),
            Some(publishedAt) => (PostStatus::Published, Some(publishedAt)),
            None => (PostStatus::Published, Some(now)),
        }
    }
}

/// The editable fields of a post, the input of the create and update actions.
///
/// A missing slug is generated from the title, a missing author falls back to the editor, and
/// missing content keeps the current document.
pub struct PostData {
    pub title: String,
    pub slug: Option<String>,
    pub excerpt: Option<String>,
    pub content: Option<Value>,
    pub category_id: Option<u64>,
    pub author_id: Option<u64>,
    pub featured_image_id: Option<u64>,
    pub og_image_id: Option<u64>,
    pub status: PostStatus,
    /// `None` keeps the current publish time; `Some(None)` clears it.
    pub published_at: Option<Option<Timestamp>>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub canonical_url: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub noindex: bool,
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
