use crate::blog::{Category, cache};

/// Deletes a category; its posts keep their content and lose the category link.
pub async fn delete(category: Category) -> laravel::Result<()> {
    category.delete().await?;

    cache::flush().await
}
