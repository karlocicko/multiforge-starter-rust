use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::blog::{Category, CategoryData};

/// The create and edit category form; the slug must be unique apart from the category being edited.
#[laravel::input]
pub struct CategoryRequest {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255), alpha_dash)]
    slug: Option<String>,
    #[validate(max_length(5000))]
    description: Option<String>,
    #[validate(max_length(255))]
    seo_title: Option<String>,
    #[validate(max_length(5000))]
    seo_description: Option<String>,
}

impl ValidatesRequest for CategoryRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut unique = Rule::unique(Category::slug);

        if let Some(id) = request.route("category").and_then(|id| id.parse::<u64>().ok()) {
            unique = unique.ignore(id);
        }

        Ok(rules.field("slug", [unique]))
    }
}

impl From<CategoryRequest> for CategoryData {
    fn from(request: CategoryRequest) -> Self {
        CategoryData {
            name: request.name,
            slug: request.slug,
            description: request.description,
            seo_title: request.seo_title,
            seo_description: request.seo_description,
        }
    }
}
