use std::io::Cursor;

use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageReader};
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::storage;
use laravel::validation::invalid;

use crate::blog::{MEDIA_DISK, Media, MediaData, VARIANTS};

/// Images wider or taller than this are rejected before they are decoded in full.
const MAX_DIMENSION: u32 = 8000;

/// The social sharing crop stored as `og.webp`.
const OG_SIZE: (u32, u32) = (1200, 630);

/// An upload decoded, rotated upright, and encoded as the original and every variant.
struct EncodedImage {
    width: u32,
    height: u32,
    files: Vec<(String, Vec<u8>)>,
}

/// Stores an uploaded image as WebP with its thumbnail, card, article, and OG variants.
pub async fn uploadMedia(file: &UploadedFile, data: MediaData) -> laravel::Result<Media> {
    let bytes = file.bytes().await?;

    let Some(encoded) = tokio::task::spawn_blocking(move || encodeImage(&bytes)).await?? else {
        invalid!(file => format!("The image may be at most {MAX_DIMENSION} pixels wide and tall."));
    };

    let directory = format!("media/{}", laravel::str::uuid());
    let disk = storage::disk(MEDIA_DISK)?;
    let mut size = 0;

    for (name, contents) in encoded.files {
        if name == "original" {
            size = contents.len();
        }

        disk.put(&format!("{directory}/{name}.webp"), contents).await?;
    }

    let media = create!(Media {
        disk: MEDIA_DISK,
        path: format!("{directory}/original.webp"),
        filename: "original.webp",
        original_filename: file.client_name(),
        mime_type: "image/webp",
        extension: "webp",
        size: i64::try_from(size)?,
        width: Some(i32::try_from(encoded.width)?),
        height: Some(i32::try_from(encoded.height)?),
        alt_text: data.alt_text,
        caption: data.caption,
    })
    .await?;

    Ok(media)
}

/// Returns `None` when the image is larger than `MAX_DIMENSION`.
fn encodeImage(bytes: &[u8]) -> laravel::Result<Option<EncodedImage>> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;

    let (width, height) = decoder.dimensions();

    if width > MAX_DIMENSION || height > MAX_DIMENSION {
        return Ok(None);
    }

    let orientation = decoder.orientation()?;
    let mut original = DynamicImage::from_decoder(decoder)?;
    original.apply_orientation(orientation);

    let mut files = vec![("original".to_owned(), encodeWebp(&original)?)];

    for (variant, maxWidth) in VARIANTS {
        let resized = match original.width() > maxWidth {
            true => original.resize(maxWidth, u32::MAX, FilterType::Lanczos3),
            false => original.clone(),
        };

        files.push((variant.to_owned(), encodeWebp(&resized)?));
    }

    let og = original.resize_to_fill(OG_SIZE.0, OG_SIZE.1, FilterType::Lanczos3);
    files.push(("og".to_owned(), encodeWebp(&og)?));

    Ok(Some(EncodedImage {
        width: original.width(),
        height: original.height(),
        files,
    }))
}

/// Encodes losslessly, the only WebP mode the pure-Rust encoder supports.
fn encodeWebp(image: &DynamicImage) -> laravel::Result<Vec<u8>> {
    let mut output = Vec::new();
    let encoder = WebPEncoder::new_lossless(&mut output);

    match image.color().has_alpha() {
        true => image.to_rgba8().write_with_encoder(encoder)?,
        false => image.to_rgb8().write_with_encoder(encoder)?,
    }

    Ok(output)
}
