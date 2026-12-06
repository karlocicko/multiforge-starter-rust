//! Site-wide configuration shared by the admin and the public blog.

mod setting;
mod settings;

pub use setting::Setting;
pub use settings::{SiteSettings, SocialLinks};
