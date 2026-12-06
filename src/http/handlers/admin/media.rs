use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::blog::Media;
use crate::blog::actions;
use crate::http::requests::admin::{StoreMediaRequest, UpdateMediaRequest};
use crate::http::toast;
use crate::http::viewModels::admin::{MediaIndexPage, SearchFilters, UploadedMedia};
use crate::http::viewModels::mapPage;

pub async fn index(Query(filters): Query<SearchFilters>) -> laravel::Result<Page> {
    let page = Media::query()
        .filter(
            filters
                .term()
                .map(|term| Media::original_filename.contains(term) | Media::alt_text.contains(term)),
        )
        .order_by(Media::created_at.desc())
        .order_by(Media::id.desc())
        .paginate(24)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "admin/media/Index",
        MediaIndexPage {
            media: mapPage(page, Media::resource).await?,
            filters,
        },
    ))
}

/// Uploads are sent with `fetch` so the uploader can use the new image right away.
pub async fn store(Valid(form): Valid<StoreMediaRequest>) -> laravel::Result<Json<UploadedMedia>> {
    let (file, data) = form.intoParts();
    let uploaded = actions::media::uploadMedia(&file, data).await?;

    Ok(Json(UploadedMedia {
        media: uploaded.resource().await?,
    }))
}

pub async fn update(media: Media, Valid(form): Valid<UpdateMediaRequest>) -> laravel::Result<Redirect> {
    actions::media::updateMedia(media, form.into()).await?;

    toast::success("Media updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(media: Media) -> laravel::Result<Redirect> {
    actions::media::deleteMedia(media).await?;

    toast::success("Media deleted.")?;

    Ok(redirect!(index))
}
