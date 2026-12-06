//! Site-wide configuration shared by the admin and the public blog.

pub mod actions;
mod setting;
mod settings;

pub use setting::Setting;
pub use settings::{SiteSettings, SocialLinks};
