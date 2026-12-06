mod authors;
mod categories;
mod dashboard;
mod media;
mod posts;
mod redirects;
mod settings;

pub use authors::{AuthorIndexPage, AuthorRow};
pub use categories::{CategoryEditPage, CategoryForm, CategoryIndexPage, CategoryRow};
pub use dashboard::{DashboardPage, PostStats, RecentPost};
pub use media::{MediaIndexPage, UploadedMedia};
pub use posts::{PostFilters, PostForm, PostFormPage, PostIndexPage, PostRow, PostSort, SortDirection, StatusOption};
pub use redirects::{RedirectEditPage, RedirectIndexPage, RedirectRow};
pub use settings::SettingsEditPage;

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
