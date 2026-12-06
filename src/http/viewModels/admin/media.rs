use laravel::pagination::Paginator;
use serde::Serialize;

use crate::blog::MediaResource;
use crate::http::viewModels::admin::SearchFilters;

/// `admin/media/Index`
#[derive(Serialize)]
pub struct MediaIndexPage {
    pub media: Paginator<MediaResource>,
    pub filters: SearchFilters,
}

/// The JSON answer to an upload, which the uploader selects right away.
#[derive(Serialize)]
pub struct UploadedMedia {
    pub media: MediaResource,
}
