use laravel::prelude::*;

/// A slug derived from `source`, falling back to `fallback`, that `isTaken` reports free.
///
/// A taken slug gets a counter suffix, such as `my-post-1`, until a free one is found.
pub async fn uniqueSlug<F, Fut>(source: &str, fallback: &str, mut isTaken: F) -> laravel::Result<String>
where
    F: FnMut(String) -> Fut,
    Fut: Future<Output = laravel::Result<bool>>,
{
    let base = match source.ascii().slug() {
        slug if slug.is_empty() => fallback.to_owned(),
        slug => slug,
    };

    let mut candidate = base.clone();
    let mut counter = 1;

    while isTaken(candidate.clone()).await? {
        candidate = format!("{base}-{counter}");
        counter += 1;
    }

    Ok(candidate)
}

#[cfg(test)]
mod tests {
    use super::uniqueSlug;

    #[tokio::test]
    async fn takenSlugsGetTheNextFreeSuffix() {
        let taken = ["my-post", "my-post-1"];

        let slug = uniqueSlug("My Post", "post", |candidate| async move {
            Ok(taken.contains(&candidate.as_str()))
        })
        .await
        .unwrap();

        assert_eq!(slug, "my-post-2");
    }

    #[tokio::test]
    async fn aSourceWithoutSlugCharactersUsesTheFallback() {
        let slug = uniqueSlug("!!!", "post", |_| async { Ok(false) }).await.unwrap();

        assert_eq!(slug, "post");
    }
}
