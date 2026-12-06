use laravel::cache;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;

use super::SLUG_LOCK;
use crate::accounts::User;
use crate::blog::{AuthorData, cache as blog_cache};

/// Creates an author account, already verified, with a unique slug.
pub async fn createAuthor(data: AuthorData, password: &Password) -> laravel::Result<User> {
    let author = cache::lock(SLUG_LOCK, 10.seconds())?
        .block(5.seconds())
        .get(async || {
            let slug = User::uniqueSlug(data.slug.as_deref().unwrap_or(&data.name), None).await?;

            create!(User {
                name: &data.name,
                slug: Some(slug),
                email: &data.email,
                password,
                bio: data.bio.clone(),
                website_url: data.website_url.clone(),
                linkedin_url: data.linkedin_url.clone(),
                x_url: data.x_url.clone(),
                email_verified_at: laravel::now(),
            })
            .await
        })
        .await?;

    blog_cache::flush().await?;

    Ok(author)
}
