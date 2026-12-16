use laravel::model::model;
use laravel::time::Timestamp;

/// One site-wide setting stored as a key/value row (registration, maintenance mode, …).
#[model]
pub struct Setting {
    pub id: u64,
    pub key: String,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
