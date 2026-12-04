/// `POST /api/admin/auth/password/forgot`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct ForgotPasswordRequest {
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required"),
        email.message("validation.email"),
        max_length(255).message("validation.max_length|max=:max"),
    )]
    pub email: String,
}
