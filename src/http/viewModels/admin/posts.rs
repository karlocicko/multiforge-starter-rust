use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::blog::{Media, MediaResource, Post, PostStatus};
use crate::http::viewModels::blog::{AuthorSummary, CategorySummary};

/// The column the post list is sorted by.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostSort {
    #[default]
    UpdatedAt,
    PublishedAt,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    #[default]
    Desc,
}

/// The search, status, category, and sort controls of the post list.
#[laravel::query]
#[derive(Serialize)]
pub struct PostFilters {
    #[default]
    #[validate(max_length(100))]
    pub search: String,
    pub status: Option<PostStatus>,
    pub category_id: Option<u64>,
    #[default]
    pub sort: PostSort,
    #[default]
    pub direction: SortDirection,
}

impl PostFilters {
    /// The trimmed search term, or `None` when the box is empty.
    pub fn term(&self) -> Option<&str> {
        Some(self.search.trim()).filter(|term| !term.is_empty())
    }
}

/// A choice in the status select.
#[derive(Serialize)]
pub struct StatusOption {
    pub value: PostStatus,
    pub label: &'static str,
}

impl StatusOption {
    pub fn all() -> Vec<Self> {
        PostStatus::ALL
            .into_iter()
            .map(|status| StatusOption {
                value: status,
                label: status.label(),
            })
            .collect()
    }
}

/// `admin/posts/Index`
#[derive(Serialize)]
pub struct PostIndexPage {
    pub posts: Paginator<PostRow>,
    pub filters: PostFilters,
    pub categories: Vec<CategorySummary>,
    pub statuses: Vec<StatusOption>,
}

#[derive(Serialize)]
pub struct PostRow {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub updated_at: Timestamp,
    pub category: Option<CategorySummary>,
    pub author: AuthorSummary,
    pub featured_image: Option<MediaResource>,
}

impl PostRow {
    /// Expects the post's author, category, and featured image to be loaded.
    pub async fn new(post: &Post) -> laravel::Result<Self> {
        Ok(PostRow {
            id: post.id,
            title: post.title.clone(),
            slug: post.slug.clone(),
            status: post.status,
            published_at: post.published_at,
            updated_at: post.updated_at,
            category: post.category.as_ref().map(CategorySummary::from),
            author: AuthorSummary::from(&*post.author),
            featured_image: Media::resourceOf(post.featured_image.as_ref()).await?,
        })
    }
}

/// `admin/posts/Form`, for a new post when `post` is `None`.
#[derive(Serialize)]
pub struct PostFormPage {
    pub post: Option<PostForm>,
    pub categories: Vec<CategorySummary>,
    pub authors: Vec<AuthorSummary>,
    pub statuses: Vec<StatusOption>,
}

/// The fields the post editor edits.
#[derive(Serialize)]
pub struct PostForm {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: Value,
    pub category_id: Option<u64>,
    pub user_id: u64,
    pub featured_image_id: Option<u64>,
    pub og_image_id: Option<u64>,
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub canonical_url: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub noindex: bool,
    pub featured_image: Option<MediaResource>,
    pub og_image: Option<MediaResource>,
    pub slug_locked: bool,
    pub public_url: Option<String>,
}

impl PostForm {
    /// Expects the post's featured and OG images to be loaded.
    pub async fn new(post: Post) -> laravel::Result<Self> {
        Ok(PostForm {
            featured_image: Media::resourceOf(post.featured_image.as_ref()).await?,
            og_image: Media::resourceOf(post.og_image.as_ref()).await?,
            slug_locked: post.isSlugLocked(),
            public_url: post.isPubliclyVisible().then(|| post.publicPath()),
            id: post.id,
            title: post.title,
            slug: post.slug,
            excerpt: post.excerpt,
            content: post.content,
            category_id: post.category_id,
            user_id: post.user_id,
            featured_image_id: post.featured_image_id,
            og_image_id: post.og_image_id,
            status: post.status,
            published_at: post.published_at,
            seo_title: post.seo_title,
            seo_description: post.seo_description,
            canonical_url: post.canonical_url,
            og_title: post.og_title,
            og_description: post.og_description,
            noindex: post.noindex,
        })
    }
}
