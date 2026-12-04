use laravel::model::model;
use laravel::time::Timestamp;

/// One hashed recovery code. The plain code is shown once, then only this SHA-256 is stored.
#[model]
pub struct TwoFactorRecoveryCode {
    pub id: i64,
    pub user_id: i64,
    pub code_hash: String,
    pub used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
