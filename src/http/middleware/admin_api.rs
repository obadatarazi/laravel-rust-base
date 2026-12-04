//! Middleware for `/api/admin`, in the order `src/routes/api.rs` runs them:
//!
//! 1. [`ensure_admin_api_enabled`]: a kill switch (`ADMIN_API_ENABLED`). Off → 403 for every
//!    admin route, login included. It is not the protection; the next three are.
//! 2. `Authenticate::via::<AdminTokens>()` (Laravel): no or unknown bearer token → 401.
//! 3. [`ensure_admin_user`]: a token of a non-admin or inactive user → 403.
//! 4. [`ensure_permission`] per action: AromaCare's `permission:MANAGE_X|PERMISSION_..._X` → 403.
//!
//! Read `features/auth/README.md`.

use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::actions::admin_auth;
use crate::config::services::AdminApi;
use crate::constant::Permission;
use crate::exceptions::AuthError;
use crate::models::User;
use crate::policies::AdminPolicy;

/// Closes the whole admin API unless `ADMIN_API_ENABLED=true`. Safe default for a fresh clone;
/// bearer auth and permissions apply on top when it is on.
#[middleware]
pub async fn ensure_admin_api_enabled(
    admin: Section<AdminApi>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    laravel::abort_unless(admin.enabled, 403)?;

    Ok(next.run(request).await)
}

/// 403 unless the signed-in user is an active admin (AromaCare's `UserType::ADMIN` check).
/// Runs after `Authenticate::via`, so a user is always present; a missing one is a 401.
#[middleware]
pub async fn ensure_admin_user(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    let user = user.or_abort(401)?;

    admin_auth::ensure_can_use_admin(&user)?;

    Ok(next.run(request).await)
}

/// AromaCare's `permission:A|B|C` middleware: 403 unless one of the user's roles grants
/// `permission` or one of `permission.satisfied_by()` (`SUPER_ADMIN` grants all). Checked with
/// the documented policy API: `user.can(AdminPolicy::access, &permission)`.
#[middleware]
pub async fn ensure_permission(request: Request, next: Next, permission: Permission) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    let user = user.or_abort(401)?;

    if !user.can(AdminPolicy::access, &permission).await? {
        return Err(AuthError::MissingPermission.into());
    }

    Ok(next.run(request).await)
}
