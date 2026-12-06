use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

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
}

impl Category {
    pub fn public_path(&self) -> String {
        format!("/blog/category/{}", self.slug)
    }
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
