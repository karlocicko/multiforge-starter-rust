use laravel::model::create;

use crate::blog::{Category, CategoryData, cache};

/// Creates a category, generating a unique slug from the name when none is given.
pub async fn createCategory(data: CategoryData) -> laravel::Result<Category> {
    let slug = Category::uniqueSlug(data.slug.as_deref().unwrap_or(&data.name), None).await?;

    let category = create!(Category {
        name: &data.name,
        slug,
        description: data.description,
        seo_title: data.seo_title,
        seo_description: data.seo_description,
    })
    .await?;

    cache::flush().await?;

    Ok(category)
}
