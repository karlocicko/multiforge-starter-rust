use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::pagination::Paginator;
use laravel::storage;
use laravel::time::Timestamp;
use serde::Serialize;

/// The disk every upload is stored on; attach a Laravel Cloud bucket named `public` in production.
pub const MEDIA_DISK: &str = "public";

/// The resized WebP copies stored next to every original upload.
pub const VARIANTS: [(&str, u32); 3] = [("thumbnail", 400), ("card", 800), ("article", 1400)];

#[model]
pub struct Media {
    pub id: u64,
    pub disk: String,
    pub path: String,
    pub filename: String,
    pub original_filename: String,
    pub mime_type: String,
    pub extension: String,
    pub size: i64,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub alt_text: Option<String>,
    pub caption: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The editable descriptions of an image, the input of the upload and update actions.
pub struct MediaData {
    pub alt_text: Option<String>,
    pub caption: Option<String>,
}

/// What the admin and blog pages receive for an image.
#[derive(Clone, Debug, Serialize)]
pub struct MediaResource {
    pub id: u64,
    pub url: String,
    pub alt_text: Option<String>,
    pub caption: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub mime_type: String,
    pub original_filename: String,
    pub size: i64,
    pub variants: MediaVariants,
}

#[derive(Clone, Debug, Serialize)]
pub struct MediaVariants {
    pub thumbnail: String,
    pub card: String,
    pub article: String,
    pub og: String,
}

impl Media {
    /// The directory holding the original and its variants.
    pub fn directory(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(directory, _)| directory)
    }

    /// The storage path of a variant such as `card`, or of the original.
    pub fn variantPath(&self, variant: Option<&str>) -> String {
        match variant {
            None | Some("original") => self.path.clone(),
            Some(variant) => {
                let extension = self
                    .filename
                    .rsplit_once('.')
                    .map_or("webp", |(_, extension)| extension);

                match self.directory() {
                    "" => format!("{variant}.{extension}"),
                    directory => format!("{directory}/{variant}.{extension}"),
                }
            }
        }
    }

    pub async fn url(&self, variant: Option<&str>) -> laravel::Result<String> {
        storage::disk(&self.disk)?.url(&self.variantPath(variant)).await
    }

    pub async fn resource(&self) -> laravel::Result<MediaResource> {
        Ok(MediaResource {
            id: self.id,
            url: self.url(None).await?,
            alt_text: self.alt_text.clone(),
            caption: self.caption.clone(),
            width: self.width,
            height: self.height,
            mime_type: self.mime_type.clone(),
            original_filename: self.original_filename.clone(),
            size: self.size,
            variants: MediaVariants {
                thumbnail: self.url(Some("thumbnail")).await?,
                card: self.url(Some("card")).await?,
                article: self.url(Some("article")).await?,
                og: self.url(Some("og")).await?,
            },
        })
    }

    pub async fn resources(media: &[Media]) -> laravel::Result<Vec<MediaResource>> {
        let mut resources = Vec::with_capacity(media.len());

        for item in media {
            resources.push(item.resource().await?);
        }

        Ok(resources)
    }

    /// Turns a page of media into resources, keeping the page's links and totals.
    pub async fn resourcePage(page: Paginator<Media>) -> laravel::Result<Paginator<MediaResource>> {
        let mut resources = Self::resources(page.items()).await?.into_iter();

        Ok(page.map(|_| resources.next().expect("one resource per media item")))
    }
}

#[factory(Media)]
pub struct MediaFactory;

impl MediaFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Media> {
        let directory = format!("media/{}", fake.unique().alphanumeric(16).to_lowercase());

        create!(Media {
            disk: "public",
            path: format!("{directory}/original.webp"),
            filename: "original.webp",
            original_filename: format!("{}.jpg", fake.slug()),
            mime_type: "image/webp",
            extension: "webp",
            size: 1024_i64,
            width: Some(1600),
            height: Some(900),
        })
    }
}
