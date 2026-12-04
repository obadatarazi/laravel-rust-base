//! `/api/admin/users`: list, create, update, delete, and assign roles.

use laravel::model::update;
use laravel::prelude::*;

use crate::actions::admin_auth;
use crate::http::api_base::{self, ApiResponse, PaginatedResponse};
use crate::http::query_filter::{QueryFilter, UserFilter};
use crate::http::requests::admin::{AssignRolesRequest, StoreAdminUserRequest, UpdateAdminUserRequest};
use crate::http::resources::AdminUserResource;
use crate::i18n;
use crate::models::{Role, User};

type One = Json<ApiResponse<AdminUserResource>>;

pub async fn index(Query(filter): Query<UserFilter>) -> laravel::Result<Json<PaginatedResponse<AdminUserResource>>> {
    let page = filter.apply(User::query()).paginate(filter.limit()).await?;
    let current = page.current_page();
    let limit = page.per_page();
    let total = page.total();
    let mut items = Vec::new();

    for user in page.into_items() {
        items.push(user_resource(&user).await?);
    }

    Ok(api_base::paginated_meta(current, limit, total, items))
}

pub async fn store(Valid(input): Valid<StoreAdminUserRequest>) -> laravel::Result<(StatusCode, One)> {
    let role_ids = input.role_ids.clone().unwrap_or_default();
    let user = admin_auth::create_admin_user(
        &input.name,
        &input.email,
        &input.password,
        input.is_admin.unwrap_or(true),
        input.active.unwrap_or(true),
        &role_ids,
    )
    .await?;

    Ok(api_base::created(user_resource(&user).await?))
}

pub async fn show(user: User) -> laravel::Result<One> {
    Ok(api_base::ok(user_resource(&user).await?))
}

pub async fn update(mut user: User, Valid(input): Valid<UpdateAdminUserRequest>) -> laravel::Result<One> {
    if (input.is_admin == Some(false) || input.active == Some(false)) && user.is_admin && user.active {
        admin_auth::ensure_not_last_super_admin(&user).await?;
    }

    if let Some(name) = input.name.as_deref() {
        update!(user { name }).await?;
    }
    if let Some(email) = input.email.as_deref() {
        update!(user { email }).await?;
    }
    if let Some(is_admin) = input.is_admin {
        update!(user { is_admin }).await?;
    }
    if let Some(active) = input.active {
        update!(user { active }).await?;
    }

    admin_auth::forget_permission_cache(user.id).await?;

    Ok(api_base::ok(user_resource(&user).await?))
}

pub async fn destroy(user: User) -> laravel::Result<One> {
    let resource = user_resource(&user).await?;
    admin_auth::delete_user(user).await?;

    Ok(api_base::ok(resource))
}

/// `POST /api/admin/users/{user}/roles`.
pub async fn assign_roles(mut user: User, Valid(input): Valid<AssignRolesRequest>) -> laravel::Result<One> {
    admin_auth::assign_roles(&mut user, &input.role_ids, input.replace.unwrap_or(true)).await?;

    Ok(api_base::ok(user_resource(&user).await?))
}

/// `DELETE /api/admin/users/{user}/roles/{role}`.
pub async fn remove_role(mut user: User, role: Role) -> laravel::Result<One> {
    admin_auth::remove_role_from_user(&mut user, &role).await?;

    Ok(Json(
        ApiResponse::new(user_resource(&user).await?).with_message(i18n::trans("auth.role_removed")),
    ))
}

async fn user_resource(user: &User) -> laravel::Result<AdminUserResource> {
    let (roles, permissions) = admin_auth::roles_and_permissions(user).await?;

    Ok(AdminUserResource::make(user, roles, permissions))
}
