use laravel::auth::{Access, policy};

use crate::accounts::User;
use crate::blog::Post;

/// The editable fields of an author's account and public byline.
///
/// A missing slug is generated from the name. The password is passed to the actions separately.
pub struct AuthorData {
    pub name: String,
    pub slug: Option<String>,
    pub email: String,
    pub bio: Option<String>,
    pub website_url: Option<String>,
    pub linkedin_url: Option<String>,
    pub x_url: Option<String>,
}

pub struct AuthorPolicy;

#[policy]
impl AuthorPolicy {
    /// Authors can't delete themselves, or anyone whose posts would go with them.
    pub async fn delete(user: &User, author: &User) -> laravel::Result<Access> {
        let has_posts = Post::query().filter(Post::user_id.eq(author.id)).exists().await?;

        Ok(match Self::can_delete(user, author, u64::from(has_posts)) {
            true => Access::allow(),
            false => Access::deny("Authors with posts, and your own account, can't be deleted."),
        })
    }
}

impl AuthorPolicy {
    /// The delete rule for a list where post counts are already loaded.
    pub fn can_delete(user: &User, author: &User, posts_count: u64) -> bool {
        user.id != author.id && posts_count == 0
    }
}
