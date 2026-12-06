mod author;
mod category;
mod media;
mod post;
mod redirect;
mod settings;

pub use author::AuthorRequest;
pub use category::CategoryRequest;
pub use media::{StoreMediaRequest, UpdateMediaRequest};
pub use post::PostRequest;
pub use redirect::RedirectRequest;
pub use settings::{SettingsRequest, SocialLinksInput};
