/// `POST /api/admin/roles`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct StoreRoleRequest {
    #[validate(
        required.message("validation.required"),
        max_length(64).message("validation.max_length|max=:max"),
    )]
    pub code: String,
    #[validate(
        required.message("validation.required"),
        max_length(100).message("validation.max_length|max=:max"),
    )]
    pub name: String,
    pub permissions: Option<Vec<String>>,
}

/// `PUT /api/admin/roles/{role}`.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRoleRequest {
    #[validate(max_length(64).message("validation.max_length|max=:max"))]
    pub code: Option<String>,
    #[validate(max_length(100).message("validation.max_length|max=:max"))]
    pub name: Option<String>,
}

/// `PUT /api/admin/roles/{role}/permissions` and attach/detach.
#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct SyncRolePermissionsRequest {
    #[validate(required.message("validation.required"))]
    pub permissions: Vec<String>,
}

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct RolePermissionRequest {
    #[validate(required.message("validation.required"))]
    pub permission: String,
}
