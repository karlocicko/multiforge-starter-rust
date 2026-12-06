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

/// Why an upload could not be turned into WebP files.
enum Rejection {
    TooLarge,
    Unreadable,
}

/// An upload decoded, rotated upright, and encoded as the original and every variant.
struct EncodedImage {
    width: u32,
    height: u32,
    files: Vec<(String, Vec<u8>)>,
}

/// Stores an uploaded image as WebP with its thumbnail, card, article, and OG variants.
pub async fn uploadMedia(file: &UploadedFile, data: MediaData) -> laravel::Result<Media> {
    let bytes = file.bytes().await?;

    let encoded = match tokio::task::spawn_blocking(move || encodeImage(&bytes)).await?? {
        Ok(encoded) => encoded,
        Err(Rejection::TooLarge) => {
            invalid!(file => format!("The image may be at most {MAX_DIMENSION} pixels wide and tall."))
        }
        Err(Rejection::Unreadable) => invalid!(file => "The image could not be read."),
    };

    let directory = format!("media/{}", laravel::str::uuid());
    let disk = storage::disk(MEDIA_DISK)?;

    match store(&disk, &directory, file, encoded, data).await {
        Ok(media) => Ok(media),
        Err(error) => {
            // Leave no orphaned files behind; the original error is what the caller needs.
            if let Err(cleanup) = disk.delete_directory(&directory).await {
                tracing::error!(%cleanup, directory, "could not remove a failed upload");
            }

            Err(error)
        }
    }
}

/// Writes every file and the media row.
async fn store(
    disk: &storage::Disk,
    directory: &str,
    file: &UploadedFile,
    encoded: EncodedImage,
    data: MediaData,
) -> laravel::Result<Media> {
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

/// Decoding problems reject the upload; encoding problems are server errors.
fn encodeImage(bytes: &[u8]) -> laravel::Result<Result<EncodedImage, Rejection>> {
    let original = match decodeImage(bytes) {
        Ok(original) => original,
        Err(rejection) => return Ok(Err(rejection)),
    };

    let mut files = vec![("original".to_owned(), encodeWebp(&original)?)];

    for (variant, maxWidth) in VARIANTS {
        let resized = match original.width() > maxWidth {
            true => original.resize(maxWidth, u32::MAX, FilterType::Lanczos3),
            false => original.clone(),
        };

        files.push((variant.to_owned(), encodeWebp(&resized)?));
    }

    files.push(("og".to_owned(), encodeWebp(&ogCrop(&original))?));

    Ok(Ok(EncodedImage {
        width: original.width(),
        height: original.height(),
        files,
    }))
}

/// Decodes the image and rotates it upright. Oversized images are rejected from their header,
/// before their pixels are decoded.
fn decodeImage(bytes: &[u8]) -> Result<DynamicImage, Rejection> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .and_then(|reader| reader.into_decoder().map_err(std::io::Error::other))
        .map_err(|_| Rejection::Unreadable)?;

    let (width, height) = decoder.dimensions();

    if width > MAX_DIMENSION || height > MAX_DIMENSION {
        return Err(Rejection::TooLarge);
    }

    let orientation = decoder.orientation().map_err(|_| Rejection::Unreadable)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|_| Rejection::Unreadable)?;
    image.apply_orientation(orientation);

    Ok(image)
}

/// The 1200×630 social crop. Cropping to the aspect ratio first keeps the intermediate image
/// small even for extreme shapes such as 1×8000, which `resize_to_fill` would blow up.
fn ogCrop(image: &DynamicImage) -> DynamicImage {
    let (width, height) = (u64::from(image.width()), u64::from(image.height()));
    let (targetWidth, targetHeight) = (u64::from(OG_SIZE.0), u64::from(OG_SIZE.1));

    let (cropWidth, cropHeight) = match width * targetHeight > height * targetWidth {
        true => ((height * targetWidth / targetHeight).max(1), height),
        false => (width, (width * targetHeight / targetWidth).max(1)),
    };
    let x = (width - cropWidth) / 2;
    let y = (height - cropHeight) / 2;

    // Every value is bounded by the source size, which fits in u32.
    let cropped = image.crop_imm(x as u32, y as u32, cropWidth as u32, cropHeight as u32);

    cropped.resize_exact(OG_SIZE.0, OG_SIZE.1, FilterType::Lanczos3)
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
