use laravel::model::model;

/// One permission name a role grants, such as `PERMISSION_SHOW_EXAMPLE` (see
/// `crate::constant::Permission`).
#[model]
pub struct RolePermission {
    pub id: i64,
    pub role_id: i64,
    pub permission: String,
}
