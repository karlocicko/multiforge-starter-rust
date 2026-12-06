use laravel::http::UploadedFile;

use laravel::validation::Sometimes;

use crate::blog::{MediaChanges, MediaData};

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

/// The alt text and caption form on a media card; the editor sends only the alt text.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMediaRequest {
    #[validate(max_length(255))]
    alt_text: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    caption: Sometimes<Option<String>>,
}

impl From<UpdateMediaRequest> for MediaChanges {
    fn from(request: UpdateMediaRequest) -> Self {
        MediaChanges {
            alt_text: request.alt_text.present().cloned(),
            caption: request.caption.present().cloned(),
        }
    }
}
