use laravel::http::UploadedFile;

use crate::blog::MediaData;

/// An image upload from the media library, the post editor, or the settings page.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreMediaRequest {
    #[validate(required, mimes("jpg", "jpeg", "png", "webp"), max_kilobytes(10240))]
    pub file: UploadedFile,
    #[validate(max_length(255))]
    alt_text: Option<String>,
    #[validate(max_length(255))]
    caption: Option<String>,
}

impl StoreMediaRequest {
    /// Splits the upload from the descriptions saved with it.
    pub fn intoParts(self) -> (UploadedFile, MediaData) {
        (
            self.file,
            MediaData {
                alt_text: self.alt_text,
                caption: self.caption,
            },
        )
    }
}

/// The alt text and caption form on a media card.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMediaRequest {
    #[validate(max_length(255))]
    alt_text: Option<String>,
    #[validate(max_length(255))]
    caption: Option<String>,
}

impl From<UpdateMediaRequest> for MediaData {
    fn from(request: UpdateMediaRequest) -> Self {
        MediaData {
            alt_text: request.alt_text,
            caption: request.caption,
        }
    }
}
