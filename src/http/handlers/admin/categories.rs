use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::blog::Category;
use crate::blog::actions::categories;
use crate::http::requests::admin::CategoryRequest;
use crate::http::toast;
use crate::http::viewModels::admin::{CategoryEditPage, CategoryIndexPage, CategoryRow, SearchFilters};

pub async fn index(Query(filters): Query<SearchFilters>) -> laravel::Result<Page> {
    let categories = Category::query()
        .with_count(Category::posts)
        .filter(filters.term().map(|term| Category::name.contains(term)))
        .order_by(Category::name.asc())
        .order_by(Category::id.asc())
        .paginate(20)
        .await?
        .appends(&filters)
        .map(CategoryRow::from);

    Ok(inertia::render(
        "admin/categories/Index",
        CategoryIndexPage { categories, filters },
    ))
}

pub async fn store(Valid(form): Valid<CategoryRequest>) -> laravel::Result<Redirect> {
    categories::createCategory(form.into()).await?;

    toast::success("Category created.")?;

    Ok(redirect!(index))
}

pub async fn edit(category: Category) -> laravel::Result<Page> {
    head::merge(Head::new().title(format!("Edit {}", category.name)));

    Ok(inertia::render(
        "admin/categories/Edit",
        CategoryEditPage {
            category: category.into(),
        },
    ))
}

pub async fn update(category: Category, Valid(form): Valid<CategoryRequest>) -> laravel::Result<Redirect> {
    categories::updateCategory(category, form.into()).await?;

    toast::success("Category updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(category: Category) -> laravel::Result<Redirect> {
    categories::deleteCategory(category).await?;

    toast::success("Category deleted.")?;

    Ok(redirect!(index))
}
