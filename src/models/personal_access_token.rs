use laravel::model::model;
use laravel::time::Timestamp;

/// An admin API bearer token. `token` is the SHA-256 (hex) of the token the client holds; the
/// plain token is shown once, at login, and never stored.
#[model]
pub struct PersonalAccessToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub token: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
