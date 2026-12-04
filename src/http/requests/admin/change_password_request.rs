use laravel::hash::Password;

/// `POST /api/admin/auth/password`.
///
/// `confirmed` looks for a `password_confirmation` key (validation.md). `currentPassword` is
/// accepted as an alias.
#[laravel::input]
#[validate(anyone)]
pub struct ChangePasswordRequest {
    #[serde(alias = "currentPassword")]
    #[validate(required.message("validation.required"))]
    pub current_password: Password,
    #[validate(
        required.message("validation.required"),
        password(min = 12).message("validation.password"),
        confirmed.message("validation.confirmed"),
    )]
    pub password: Password,
}
