use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::blog::Post;

#[model]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
}

impl Category {
    /// A slug derived from `source` that no other category has, falling back to `category`.
    pub async fn unique_slug(source: &str, ignore: Option<u64>) -> laravel::Result<String> {
        let base = match source.ascii().slug() {
            slug if slug.is_empty() => "category".to_owned(),
            slug => slug,
        };

        let mut candidate = base.clone();
        let mut counter = 1;

        loop {
            let taken = Category::query()
                .filter(Category::slug.eq(&candidate))
                .filter(ignore.map(|id| Category::id.ne(id)))
                .exists()
                .await?;

            if !taken {
                return Ok(candidate);
            }

            candidate = format!("{base}-{counter}");
            counter += 1;
        }
    }

    pub fn public_path(&self) -> String {
        format!("/blog/category/{}", self.slug)
    }
}

/// The editable fields of a category, the input of the create and update actions.
///
/// A missing slug is generated from the name.
pub struct CategoryData {
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = fake.words(2);

        create!(Category {
            slug: format!(
                "{}-{}",
                name.ascii().slug(),
                fake.unique().alphanumeric(6).to_lowercase()
            ),
            name,
        })
    }
}
