use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::accounts::User;
use crate::blog::AuthorData;

/// The create and edit author form. `slugifySlug` turns a typed slug into a URL slug first.
///
/// A new author needs a password; when editing, a blank password keeps the current one.
#[laravel::input]
pub struct AuthorRequest {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255), alpha_dash)]
    slug: Option<String>,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(password)]
    password: Option<Password>,
    #[validate(max_length(5000))]
    bio: Option<String>,
    #[validate(url, max_length(2048))]
    website_url: Option<String>,
    #[validate(url, max_length(2048))]
    linkedin_url: Option<String>,
    #[validate(url, max_length(2048))]
    x_url: Option<String>,
}

impl AuthorRequest {
    /// Splits the form into the author's profile and the password, which only the actions hash and store.
    pub fn intoParts(self) -> (AuthorData, Option<Password>) {
        let data = AuthorData {
            name: self.name,
            slug: self.slug,
            email: self.email,
            bio: self.bio,
            website_url: self.website_url,
            linkedin_url: self.linkedin_url,
            x_url: self.x_url,
        };

        (data, self.password)
    }
}

impl ValidatesRequest for AuthorRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut uniqueSlug = Rule::unique(User::slug);
        let mut uniqueEmail = Rule::unique(User::email);

        let rules = match request.route("user").and_then(|id| id.parse::<u64>().ok()) {
            Some(id) => {
                uniqueSlug = uniqueSlug.ignore(id);
                uniqueEmail = uniqueEmail.ignore(id);
                rules
            }
            None => rules.field("password", [Rule::required()]),
        };

        Ok(rules.field("slug", [uniqueSlug]).field("email", [uniqueEmail]))
    }
}
