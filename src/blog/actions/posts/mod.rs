mod createPost;
mod deletePost;
mod updatePost;

pub use createPost::createPost;
pub use deletePost::deletePost;
pub use updatePost::updatePost;

/// Serializes slug allocation, so two saves never pick the same free slug.
const SLUG_LOCK: &str = "posts.slug";
