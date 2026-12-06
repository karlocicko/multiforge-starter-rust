use laravel::pagination::Paginator;
use serde::Serialize;

use crate::blog::Category;
use crate::http::view_models::admin::SearchFilters;

/// `admin/categories/Index`
#[derive(Serialize)]
pub struct CategoryIndexPage {
    pub categories: Paginator<CategoryRow>,
    pub filters: SearchFilters,
}

#[derive(Serialize)]
pub struct CategoryRow {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub posts_count: u64,
}

impl From<Category> for CategoryRow {
    /// Expects `posts` to be counted with `with_count`.
    fn from(category: Category) -> Self {
        CategoryRow {
            posts_count: category.posts.count(),
            id: category.id,
            name: category.name,
            slug: category.slug,
        }
    }
}

/// `admin/categories/Edit`
#[derive(Serialize)]
pub struct CategoryEditPage {
    pub category: CategoryForm,
}

/// The fields the category form edits.
#[derive(Serialize)]
pub struct CategoryForm {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
}

impl From<Category> for CategoryForm {
    fn from(category: Category) -> Self {
        CategoryForm {
            id: category.id,
            name: category.name,
            slug: category.slug,
            description: category.description,
            seo_title: category.seo_title,
            seo_description: category.seo_description,
        }
    }
}
