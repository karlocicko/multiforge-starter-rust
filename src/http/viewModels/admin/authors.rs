use laravel::pagination::Paginator;
use serde::Serialize;

use crate::accounts::User;
use crate::blog::AuthorPolicy;
use crate::http::viewModels::admin::SearchFilters;

/// `admin/authors/Index`; authors are created and edited in dialogs on this page.
#[derive(Serialize)]
pub struct AuthorIndexPage {
    pub authors: Paginator<AuthorRow>,
    pub filters: SearchFilters,
}

#[derive(Serialize)]
pub struct AuthorRow {
    pub id: u64,
    pub name: String,
    pub slug: Option<String>,
    pub email: String,
    pub bio: Option<String>,
    pub website_url: Option<String>,
    pub linkedin_url: Option<String>,
    pub x_url: Option<String>,
    pub posts_count: u64,
    pub can_delete: bool,
}

impl AuthorRow {
    /// Expects `posts` to be counted with `with_count`.
    pub fn new(author: User, viewer: &User) -> Self {
        let postsCount = author.posts.count();

        AuthorRow {
            can_delete: AuthorPolicy::canDelete(viewer, &author, postsCount),
            posts_count: postsCount,
            id: author.id,
            name: author.name,
            slug: author.slug,
            email: author.email,
            bio: author.bio,
            website_url: author.website_url,
            linkedin_url: author.linkedin_url,
            x_url: author.x_url,
        }
    }
}
