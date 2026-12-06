use laravel::cache;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;

use super::User;

/// Registration stays open only until the first user (the site's admin) exists.
pub async fn isOpen() -> laravel::Result<bool> {
    Ok(!User::query().exists().await?)
}

/// Create the first, already-verified admin account, or fail with a `404` once registration has closed.
pub async fn registerAdmin(name: &str, email: &str, password: &Password) -> laravel::Result<User> {
    cache::lock("accounts.registration", 10.seconds())?
        .block(5.seconds())
        .get(async || {
            if !isOpen().await? {
                laravel::abort!(404);
            }

            create!(User {
                name,
                slug: Some(User::uniqueSlug(name, None).await?),
                email,
                password,
                email_verified_at: laravel::now(),
            })
            .await
        })
        .await
}
