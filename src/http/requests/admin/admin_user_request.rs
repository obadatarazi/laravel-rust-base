use laravel::hash::Password;

/// `POST /api/admin/users`.
///
/// `confirmed` looks for `password_confirmation` (validation.md). camelCase aliases are accepted
/// for the other fields.
#[laravel::input]
#[validate(anyone)]
pub struct StoreAdminUserRequest {
    #[validate(
        required.message("validation.required"),
        max_length(255).message("validation.max_length|max=:max"),
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required"),
        email.message("validation.email"),
        max_length(255).message("validation.max_length|max=:max"),
        unique(crate::models::User::email).message("validation.unique"),
    )]
    pub email: String,
    #[validate(
        required.message("validation.required"),
        password(min = 12).message("validation.password"),
        confirmed.message("validation.confirmed"),
    )]
    pub password: Password,
    #[serde(alias = "isAdmin")]
    pub is_admin: Option<bool>,
    pub active: Option<bool>,
    #[serde(alias = "roleIds")]
    pub role_ids: Option<Vec<i64>>,
}

/// `PUT /api/admin/users/{user}`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAdminUserRequest {
    #[validate(max_length(255).message("validation.max_length|max=:max"))]
    pub name: Option<String>,
    #[transform(lowercase)]
    #[validate(
        email.message("validation.email"),
        max_length(255).message("validation.max_length|max=:max"),
        unique(crate::models::User::email, ignore = route("user")).message("validation.unique"),
    )]
    pub email: Option<String>,
    pub is_admin: Option<bool>,
    pub active: Option<bool>,
}

/// `POST /api/admin/users/{user}/roles` (replace or attach).
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct AssignRolesRequest {
    #[validate(required.message("validation.required"))]
    pub role_ids: Vec<i64>,
    /// When true (default), roles not listed are detached.
    pub replace: Option<bool>,
}
