use laravel::hash::Password;

/// `POST /api/admin/auth/two-factor/challenge`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct TwoFactorChallengeRequest {
    #[validate(required.message("validation.required"))]
    pub challenge_token: String,
    pub code: Option<String>,
    pub recovery_code: Option<String>,
}

/// `POST /api/admin/auth/two-factor/confirm`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmTwoFactorRequest {
    #[validate(required.message("validation.required"))]
    pub code: String,
}

/// `POST /api/admin/auth/two-factor/disable`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct DisableTwoFactorRequest {
    #[validate(required.message("validation.required"))]
    pub password: Password,
    pub code: Option<String>,
    pub recovery_code: Option<String>,
}

/// `POST /api/admin/auth/two-factor/recovery-codes`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct RegenerateRecoveryCodesRequest {
    #[validate(required.message("validation.required"))]
    pub password: Password,
}
