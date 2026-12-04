use laravel::hash::Password;

/// `POST /api/admin/auth/login`, AromaCare's admin `LoginRequest` (`email`, `password`).
///
/// `password` is a `laravel::hash::Password`, so it never shows in logs (hashing.md, "Password
/// fields"). The email is lowercased first, as authentication.md recommends for SQLite and
/// PostgreSQL, where comparisons are case-sensitive.
#[laravel::input]
#[validate(anyone)]
pub struct LoginRequest {
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required"),
        email.message("validation.email"),
        max_length(255).message("validation.max_length|max=:max"),
    )]
    pub email: String,
    #[validate(required.message("validation.required"))]
    pub password: Password,
}
