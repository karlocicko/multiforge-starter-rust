use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// The HTTP statuses an editor may choose for a redirect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum RedirectStatus {
    #[serde(rename = "301")]
    MovedPermanently,
    #[serde(rename = "302")]
    Found,
    #[serde(rename = "307")]
    TemporaryRedirect,
    #[serde(rename = "308")]
    PermanentRedirect,
}

impl RedirectStatus {
    pub fn code(self) -> i16 {
        match self {
            RedirectStatus::MovedPermanently => 301,
            RedirectStatus::Found => 302,
            RedirectStatus::TemporaryRedirect => 307,
            RedirectStatus::PermanentRedirect => 308,
        }
    }
}

#[model]
pub struct Redirect {
    pub id: u64,
    pub from_path: String,
    pub to_path: String,
    #[default]
    pub status_code: i16,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The editable fields of a redirect, with both paths already normalized.
pub struct RedirectData {
    pub from_path: String,
    pub to_path: String,
    pub status: RedirectStatus,
}

impl Redirect {
    /// The redirect for a request path, if one is configured.
    pub async fn for_path(path: &str) -> laravel::Result<Option<Redirect>> {
        Redirect::query()
            .filter(Redirect::from_path.eq(Redirect::normalize_path(path)))
            .first()
            .await
    }

    /// Normalizes a path or absolute URL to `/segment/...` without a trailing slash.
    pub fn normalize_path(path: &str) -> String {
        let path = path.trim();
        let path = ["http://", "https://"]
            .iter()
            .find_map(|scheme| path.strip_prefix(scheme))
            .map_or(path, |rest| rest.find('/').map_or("/", |at| &rest[at..]));
        let path = path.split(['?', '#']).next().unwrap_or_default();
        let trimmed = path.trim_matches('/');

        format!("/{trimmed}")
    }
}

#[factory(Redirect)]
pub struct RedirectFactory;

impl RedirectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Redirect> {
        create!(Redirect {
            from_path: format!("/old/{}", fake.unique().alphanumeric(10).to_lowercase()),
            to_path: format!("/blog/{}", fake.slug()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Redirect;

    #[test]
    fn normalizes_paths_and_urls() {
        assert_eq!(Redirect::normalize_path(""), "/");
        assert_eq!(Redirect::normalize_path(" blog/old/ "), "/blog/old");
        assert_eq!(Redirect::normalize_path("//blog//"), "/blog");
        assert_eq!(Redirect::normalize_path("https://example.com"), "/");
        assert_eq!(Redirect::normalize_path("https://example.com/blog/a/?x=1"), "/blog/a");
    }
}
