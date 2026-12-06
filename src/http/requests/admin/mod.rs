mod author;
mod category;
mod media;
mod redirect;

pub use author::AuthorRequest;
pub use category::CategoryRequest;
pub use media::{StoreMediaRequest, UpdateMediaRequest};
pub use redirect::RedirectRequest;
