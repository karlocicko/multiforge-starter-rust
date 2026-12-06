use laravel::pagination::Paginator;
use serde::Serialize;

use crate::blog::Redirect;
use crate::http::view_models::admin::SearchFilters;

/// `admin/redirects/Index`
#[derive(Serialize)]
pub struct RedirectIndexPage {
    pub redirects: Paginator<RedirectRow>,
    pub filters: SearchFilters,
}

/// `admin/redirects/Edit`
#[derive(Serialize)]
pub struct RedirectEditPage {
    pub redirect: RedirectRow,
}

/// A redirect in the list and in the edit form, which show the same fields.
#[derive(Serialize)]
pub struct RedirectRow {
    pub id: u64,
    pub from_path: String,
    pub to_path: String,
    pub status_code: i16,
}

impl From<Redirect> for RedirectRow {
    fn from(redirect: Redirect) -> Self {
        RedirectRow {
            id: redirect.id,
            from_path: redirect.from_path,
            to_path: redirect.to_path,
            status_code: redirect.status_code,
        }
    }
}
