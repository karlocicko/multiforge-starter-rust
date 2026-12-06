use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::blog::Post;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub slug: Option<String>,
    pub email: String,
    pub bio: Option<String>,
    pub website_url: Option<String>,
    pub linkedin_url: Option<String>,
    pub x_url: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The posts this user wrote, as their author.
    #[has_many]
    pub posts: HasMany<Post>,
}

impl User {
    /// The author's public profile, such as `/blog/authors/jane-doe`.
    pub fn public_path(&self) -> String {
        match &self.slug {
            Some(slug) => format!("/blog/authors/{slug}"),
            None => format!("/blog/authors/{}", self.id),
        }
    }

    /// The author's profile links, for `sameAs` in structured data.
    pub fn same_as_urls(&self) -> Vec<&str> {
        [&self.website_url, &self.linkedin_url, &self.x_url]
            .into_iter()
            .filter_map(|url| url.as_deref())
            .collect()
    }

    /// A slug derived from `source` that no other user has, falling back to `author`...
    pub async fn unique_slug(source: &str, ignore: Option<u64>) -> laravel::Result<String> {
        let base = match source.ascii().slug() {
            slug if slug.is_empty() => "author".to_owned(),
            slug => slug,
        };

        let mut candidate = base.clone();
        let mut counter = 1;

        loop {
            let mut taken = User::query().filter(User::slug.eq(&candidate));

            if let Some(id) = ignore {
                taken = taken.filter(User::id.ne(id));
            }

            if !taken.exists().await? {
                return Ok(candidate);
            }

            candidate = format!("{base}-{counter}");
            counter += 1;
        }
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        let name = fake.name();

        create!(User {
            slug: Some(format!(
                "{}-{}",
                name.ascii().slug(),
                fake.unique().alphanumeric(8).to_lowercase()
            )),
            name,
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
