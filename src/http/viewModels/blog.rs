//! Props of the public blog pages, also used by the admin post preview.

use laravel::pagination::Paginator;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::accounts::User;
use crate::blog::{Category, Media, MediaResource, Post};

/// An author's name and profile link.
#[derive(Clone, Serialize, Deserialize)]
pub struct AuthorSummary {
    pub id: u64,
    pub name: String,
    pub slug: Option<String>,
}

impl From<&User> for AuthorSummary {
    fn from(user: &User) -> Self {
        AuthorSummary {
            id: user.id,
            name: user.name.clone(),
            slug: user.slug.clone(),
        }
    }
}

/// A category's name and link.
#[derive(Clone, Serialize, Deserialize)]
pub struct CategorySummary {
    pub id: u64,
    pub name: String,
    pub slug: String,
}

impl From<&Category> for CategorySummary {
    fn from(category: &Category) -> Self {
        CategorySummary {
            id: category.id,
            name: category.name.clone(),
            slug: category.slug.clone(),
        }
    }
}

/// A post in a list of posts.
#[derive(Clone, Serialize, Deserialize)]
pub struct PostCard {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub published_at: Option<Timestamp>,
    pub category: Option<CategorySummary>,
    pub featured_image: Option<MediaResource>,
    pub author: AuthorSummary,
}

impl PostCard {
    /// The relationships `new` reads.
    pub fn relations() -> impl laravel::model::IntoEager<Post> {
        (Post::author, Post::category, Post::featured_image)
    }

    /// Expects the relationships in `relations` to be loaded.
    pub async fn new(post: &Post) -> laravel::Result<Self> {
        Ok(PostCard {
            id: post.id,
            title: post.title.clone(),
            slug: post.slug.clone(),
            excerpt: post.excerpt.clone(),
            published_at: post.published_at,
            category: post.category.as_ref().map(CategorySummary::from),
            featured_image: Media::resourceOf(post.featured_image.as_ref()).await?,
            author: AuthorSummary::from(&*post.author),
        })
    }

    pub async fn many(posts: &[Post]) -> laravel::Result<Vec<Self>> {
        let mut cards = Vec::with_capacity(posts.len());

        for post in posts {
            cards.push(Self::new(post).await?);
        }

        Ok(cards)
    }
}

/// One page of a cached post list; a `Paginator` is rebuilt from it for each request.
#[derive(Serialize, Deserialize)]
pub struct CachedPostPage {
    pub posts: Vec<PostCard>,
    pub total: u64,
}

/// A full post on `blog/Show`.
#[derive(Serialize)]
pub struct PostDetail {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub content: Value,
    pub published_at: Option<Timestamp>,
    pub updated_at: Timestamp,
    pub author: AuthorSummary,
    pub category: Option<CategorySummary>,
    pub featured_image: Option<MediaResource>,
    pub is_preview: bool,
}

impl PostDetail {
    /// Expects the post's author, category, and featured image to be loaded.
    pub async fn new(post: &Post, isPreview: bool) -> laravel::Result<Self> {
        Ok(PostDetail {
            id: post.id,
            title: post.title.clone(),
            slug: post.slug.clone(),
            excerpt: post.excerpt.clone(),
            content: post.content.clone(),
            published_at: post.published_at,
            updated_at: post.updated_at,
            author: AuthorSummary::from(&*post.author),
            category: post.category.as_ref().map(CategorySummary::from),
            featured_image: Media::resourceOf(post.featured_image.as_ref()).await?,
            is_preview: isPreview,
        })
    }
}

/// `blog/Index`
#[derive(Serialize)]
pub struct BlogIndexPage {
    pub posts: Paginator<PostCard>,
}

/// `blog/Show`
#[derive(Serialize)]
pub struct BlogPostPage {
    pub post: PostDetail,
}

/// `blog/Category`
#[derive(Serialize)]
pub struct BlogCategoryPage {
    pub category: CategoryHeader,
    pub posts: Paginator<PostCard>,
}

#[derive(Serialize)]
pub struct CategoryHeader {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

impl From<&Category> for CategoryHeader {
    fn from(category: &Category) -> Self {
        CategoryHeader {
            id: category.id,
            name: category.name.clone(),
            slug: category.slug.clone(),
            description: category.description.clone(),
        }
    }
}

/// `blog/Author`
#[derive(Serialize)]
pub struct BlogAuthorPage {
    pub author: AuthorProfile,
    pub posts: Paginator<PostCard>,
}

#[derive(Serialize)]
pub struct AuthorProfile {
    pub id: u64,
    pub name: String,
    pub slug: Option<String>,
    pub bio: Option<String>,
    pub website_url: Option<String>,
    pub linkedin_url: Option<String>,
    pub x_url: Option<String>,
}

impl From<&User> for AuthorProfile {
    fn from(user: &User) -> Self {
        AuthorProfile {
            id: user.id,
            name: user.name.clone(),
            slug: user.slug.clone(),
            bio: user.bio.clone(),
            website_url: user.website_url.clone(),
            linkedin_url: user.linkedin_url.clone(),
            x_url: user.x_url.clone(),
        }
    }
}
