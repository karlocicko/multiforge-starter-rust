use laravel::cache;
use laravel::hash::Password;
use laravel::prelude::*;

use super::SLUG_LOCK;
use crate::accounts::User;
use crate::blog::actions::redirects;
use crate::blog::{AuthorData, cache as blog_cache};

/// Updates an author, and their password when one is given. Renaming their slug redirects the old profile URL to the new one.
pub async fn update(mut author: User, data: AuthorData, password: Option<&Password>) -> laravel::Result<User> {
    let old_path = author.slug.is_some().then(|| author.public_path());

    let author = cache::lock(SLUG_LOCK, 10.seconds())?
        .block(5.seconds())
        .get(async || {
            let slug = User::unique_slug(data.slug.as_deref().unwrap_or(&data.name), Some(author.id)).await?;

            let mut changes = author
                .update()
                .name(&data.name)
                .slug(Some(slug))
                .email(&data.email)
                .bio(data.bio.clone())
                .website_url(data.website_url.clone())
                .linkedin_url(data.linkedin_url.clone())
                .x_url(data.x_url.clone());

            if let Some(password) = password {
                changes = changes.password(password);
            }

            changes.await?;

            Ok(author.clone())
        })
        .await?;

    if let Some(old_path) = old_path.filter(|old_path| *old_path != author.public_path()) {
        redirects::sync_slug(&old_path, &author.public_path()).await?;
    }

    blog_cache::flush().await?;

    Ok(author)
}
