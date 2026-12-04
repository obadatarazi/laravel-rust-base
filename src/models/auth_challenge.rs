use laravel::model::model;
use laravel::time::Timestamp;

/// A short-lived login challenge (2FA). `token` is the SHA-256 of the value the client holds.
#[model]
pub struct AuthChallenge {
    pub id: i64,
    pub user_id: i64,
    pub token: String,
    pub purpose: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
