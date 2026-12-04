use laravel::auth::{Access, policy};

use crate::actions::admin_auth;
use crate::constant::Permission;
use crate::models::User;

/// Admin API abilities. Not tied to one model, like the docs' `AdminPolicy` ("Abilities without
/// a record").
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    /// Runs ahead of every ability (authorization.md, "Allowing administrators everything"):
    /// only an active admin gets as far as the permission check.
    fn before(user: &User) -> Option<bool> {
        (!user.is_admin || !user.active).then_some(false)
    }

    /// Whether the user may take an admin action that needs `permission`.
    pub async fn access(user: &User, permission: &Permission) -> laravel::Result<Access> {
        Ok(match admin_auth::has_permission(user, *permission).await? {
            true => Access::allow(),
            false => Access::deny("You do not have permission to do this."),
        })
    }
}
