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
        let hasPosts = Post::query().filter(Post::user_id.eq(author.id)).exists().await?;

        Ok(match Self::canDelete(user, author, u64::from(hasPosts)) {
            true => Access::allow(),
            false => Access::deny("Authors with posts, and your own account, can't be deleted."),
        })
    }
}

impl AuthorPolicy {
    /// The delete rule for a list where post counts are already loaded.
    pub fn canDelete(user: &User, author: &User, postsCount: u64) -> bool {
        user.id != author.id && postsCount == 0
    }
}
