use laravel::inertia::{self, Page};

use crate::blog::{Post, PostStatus};
use crate::http::viewModels::admin::{DashboardPage, PostStats, RecentPost};

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let countWith = async |status: PostStatus| Post::query().filter(Post::status.eq(status)).count().await;

    let recentPosts = Post::query()
        .with((Post::author, Post::category))
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .limit(8)
        .get()
        .await?;

    Ok(inertia::render(
        "admin/Dashboard",
        DashboardPage {
            stats: PostStats {
                published: countWith(PostStatus::Published).await?,
                drafts: countWith(PostStatus::Draft).await?,
                scheduled: countWith(PostStatus::Scheduled).await?,
            },
            recent_posts: recentPosts.iter().map(RecentPost::from).collect(),
        },
    ))
}
