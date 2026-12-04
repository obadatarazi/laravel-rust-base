use laravel::hash::Password;

/// `POST /api/admin/auth/password/reset`. `confirmed` looks for `password_confirmation`.
#[laravel::input]
#[validate(anyone)]
pub struct ResetPasswordRequest {
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required"),
        email.message("validation.email"),
        max_length(255).message("validation.max_length|max=:max"),
    )]
    pub email: String,
    #[validate(required.message("validation.required"))]
    pub token: String,
    #[validate(
        required.message("validation.required"),
        password(min = 12).message("validation.password"),
        confirmed.message("validation.confirmed"),
    )]
    pub password: Password,
}
