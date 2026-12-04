//! `/api/admin/roles`: list, create, update, delete, and manage permissions.

use laravel::prelude::*;

use crate::actions::admin_auth;
use crate::http::api_base::{self, ApiResponse, PaginatedResponse};
use crate::http::query_filter::{QueryFilter, RoleFilter};
use crate::http::requests::admin::{
    RolePermissionRequest, StoreRoleRequest, SyncRolePermissionsRequest, UpdateRoleRequest,
};
use crate::http::resources::RoleResource;
use crate::i18n;
use crate::models::{Role, RolePermission};

type One = Json<ApiResponse<RoleResource>>;

pub async fn index(Query(filter): Query<RoleFilter>) -> laravel::Result<Json<PaginatedResponse<RoleResource>>> {
    let page = filter.apply(Role::query()).paginate(filter.limit()).await?;
    let current = page.current_page();
    let limit = page.per_page();
    let total = page.total();
    let mut items = Vec::new();

    for role in page.into_items() {
        items.push(role_resource(&role).await?);
    }

    Ok(api_base::paginated_meta(current, limit, total, items))
}

pub async fn store(Valid(input): Valid<StoreRoleRequest>) -> laravel::Result<(StatusCode, One)> {
    let permissions = input.permissions.clone().unwrap_or_default();
    let role = admin_auth::create_role(&input.code, &input.name, &permissions).await?;

    Ok(api_base::created(role_resource(&role).await?))
}

pub async fn show(role: Role) -> laravel::Result<One> {
    Ok(api_base::ok(role_resource(&role).await?))
}

pub async fn update(role: Role, Valid(input): Valid<UpdateRoleRequest>) -> laravel::Result<One> {
    let role = admin_auth::update_role(role, input.code.as_deref(), input.name.as_deref()).await?;

    Ok(api_base::ok(role_resource(&role).await?))
}

pub async fn destroy(role: Role) -> laravel::Result<One> {
    let resource = role_resource(&role).await?;
    admin_auth::delete_role(role).await?;

    Ok(api_base::ok(resource))
}

/// `PUT /api/admin/roles/{role}/permissions`: replace the permission set.
pub async fn sync_permissions(role: Role, Valid(input): Valid<SyncRolePermissionsRequest>) -> laravel::Result<One> {
    admin_auth::sync_role_permissions(&role, &input.permissions).await?;

    Ok(api_base::ok(role_resource(&role).await?))
}

/// `POST /api/admin/roles/{role}/permissions`: attach one permission.
pub async fn attach_permission(role: Role, Valid(input): Valid<RolePermissionRequest>) -> laravel::Result<One> {
    admin_auth::attach_role_permission(&role, &input.permission).await?;

    Ok(api_base::ok(role_resource(&role).await?))
}

/// `DELETE /api/admin/roles/{role}/permissions/{permission}`.
pub async fn detach_permission(role: Role, permission: String) -> laravel::Result<One> {
    admin_auth::detach_role_permission(&role, &permission).await?;

    Ok(Json(
        ApiResponse::new(role_resource(&role).await?).with_message(i18n::trans("auth.permission_detached")),
    ))
}

async fn role_resource(role: &Role) -> laravel::Result<RoleResource> {
    let mut permissions: Vec<String> = RolePermission::query()
        .filter(RolePermission::role_id.eq(role.id))
        .get()
        .await?
        .into_iter()
        .map(|row| row.permission)
        .collect();
    permissions.sort();
    permissions.dedup();

    Ok(RoleResource::make(role, permissions))
}
