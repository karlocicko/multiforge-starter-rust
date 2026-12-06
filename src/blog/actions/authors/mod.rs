mod createAuthor;
mod deleteAuthor;
mod updateAuthor;

pub use createAuthor::createAuthor;
pub use deleteAuthor::deleteAuthor;
pub use updateAuthor::updateAuthor;

/// Serializes slug generation so two writes can't claim the same author slug.
const SLUG_LOCK: &str = "users.slug";
