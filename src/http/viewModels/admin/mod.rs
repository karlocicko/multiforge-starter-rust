mod authors;
mod categories;
mod media;
mod redirects;

pub use authors::{AuthorIndexPage, AuthorRow};
pub use categories::{CategoryEditPage, CategoryForm, CategoryIndexPage, CategoryRow};
pub use media::{MediaIndexPage, UploadedMedia};
pub use redirects::{RedirectEditPage, RedirectIndexPage, RedirectRow};

use serde::Serialize;

/// The search box state of an admin list page.
#[laravel::query]
#[derive(Serialize)]
pub struct SearchFilters {
    #[default]
    #[validate(max_length(100))]
    pub search: String,
}

impl SearchFilters {
    /// The trimmed search term, or `None` when the box is empty.
    pub fn term(&self) -> Option<&str> {
        Some(self.search.trim()).filter(|term| !term.is_empty())
    }
}
