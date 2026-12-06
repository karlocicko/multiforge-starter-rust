use crate::accounts::User;
use crate::blog::cache;

/// Deletes an author; `AuthorPolicy::delete` ensures they have no posts left.
pub async fn delete(author: User) -> laravel::Result<()> {
    author.delete().await?;

    cache::flush().await
}
