//! Cached public blog pages, invalidated all at once by bumping a generation number.

use std::future::Future;

use laravel::cache;
use laravel::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

const GENERATION_KEY: &str = "blog.cache.generation";

/// One cached blog page, such as the index's second page or a post by slug.
pub enum BlogCacheKey<'a> {
    Index { page: u64 },
    Post { slug: &'a str },
    Category { slug: &'a str, page: u64 },
    Author { slug: &'a str, page: u64 },
    Sitemap,
}

impl BlogCacheKey<'_> {
    fn suffix(&self) -> String {
        match self {
            BlogCacheKey::Index { page } => format!("index.{page}"),
            BlogCacheKey::Post { slug } => format!("post.{slug}"),
            BlogCacheKey::Category { slug, page } => format!("category.{slug}.{page}"),
            BlogCacheKey::Author { slug, page } => format!("author.{slug}.{page}"),
            BlogCacheKey::Sitemap => "sitemap".to_owned(),
        }
    }
}

/// The cache key for `key` in the current generation.
pub async fn key(key: BlogCacheKey<'_>) -> laravel::Result<String> {
    let generation: i64 = cache::get(GENERATION_KEY).await?.unwrap_or(0);

    Ok(format!("blog.{generation}.{}", key.suffix()))
}

/// Returns the cached value for `key`, computing and caching it for an hour when missing.
pub async fn remember<T, F>(key: BlogCacheKey<'_>, compute: impl FnOnce() -> F) -> laravel::Result<T>
where
    T: Serialize + DeserializeOwned,
    F: Future<Output = laravel::Result<T>>,
{
    let key = self::key(key).await?;

    cache::remember(&key, 1.hour(), async || compute().await).await
}

/// Makes every cached blog page stale after a post, category, author, or settings change.
///
/// The change it follows is already saved, so a cache outage is logged instead of failing the
/// request; reporting the save as failed would invite a retry that saves it twice.
pub async fn flush() -> laravel::Result<()> {
    if let Err(error) = cache::increment_or_add(GENERATION_KEY, 1, 3650.days()).await {
        tracing::error!(%error, "could not flush the blog cache");
    }

    Ok(())
}
