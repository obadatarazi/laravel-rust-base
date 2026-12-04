use laravel::model::model;
use laravel::time::Timestamp;

/// A refresh token. `token` is the SHA-256 (hex) of the value the client holds.
#[model]
pub struct RefreshToken {
    pub id: i64,
    pub user_id: i64,
    pub token: String,
    /// Tokens rotated from one login share a family. Reusing a replaced token revokes the family.
    pub family: String,
    pub access_token_id: Option<i64>,
    pub expires_at: Timestamp,
    pub replaced_at: Option<Timestamp>,
    pub replaced_by_id: Option<i64>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
