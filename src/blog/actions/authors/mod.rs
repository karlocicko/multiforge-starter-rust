mod create;
mod delete;
mod update;

pub use create::create;
pub use delete::delete;
pub use update::update;

/// Serializes slug generation so two writes can't claim the same author slug.
const SLUG_LOCK: &str = "users.slug";
