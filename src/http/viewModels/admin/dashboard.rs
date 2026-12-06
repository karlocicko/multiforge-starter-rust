use laravel::time::Timestamp;
use serde::Serialize;

use crate::blog::{Post, PostStatus};

/// `admin/Dashboard`
#[derive(Serialize)]
pub struct DashboardPage {
    pub stats: PostStats,
    #[serde(rename = "recentPosts")]
    pub recent_posts: Vec<RecentPost>,
}

/// How many posts are published, drafts, and scheduled.
#[derive(Serialize)]
pub struct PostStats {
    pub published: u64,
    pub drafts: u64,
    pub scheduled: u64,
}

#[derive(Serialize)]
pub struct RecentPost {
    pub id: u64,
    pub title: String,
    pub status: PostStatus,
    pub updated_at: Timestamp,
    pub category: Option<String>,
    pub author: String,
}

impl From<&Post> for RecentPost {
    /// Expects the post's author and category to be loaded.
    fn from(post: &Post) -> Self {
        RecentPost {
            id: post.id,
            title: post.title.clone(),
            status: post.status,
            updated_at: post.updated_at,
            category: post.category.as_ref().map(|category| category.name.clone()),
            author: post.author.name.clone(),
        }
    }
}
