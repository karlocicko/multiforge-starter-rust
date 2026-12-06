use crate::blog::{Category, CategoryData, cache};

/// Updates a category, keeping its slug unique among the other categories.
pub async fn updateCategory(mut category: Category, data: CategoryData) -> laravel::Result<Category> {
    let slug = Category::uniqueSlug(data.slug.as_deref().unwrap_or(&data.name), Some(category.id)).await?;

    category
        .update()
        .name(&data.name)
        .slug(slug)
        .description(data.description)
        .seo_title(data.seo_title)
        .seo_description(data.seo_description)
        .await?;

    cache::flush().await?;

    Ok(category)
}
