use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

/// One stored site setting; `SiteSettings` is the typed view over all of them.
#[model]
pub struct Setting {
    pub id: u64,
    pub key: String,
    pub value: Option<Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
