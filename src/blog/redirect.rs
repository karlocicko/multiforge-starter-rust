use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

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

impl Redirect {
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
