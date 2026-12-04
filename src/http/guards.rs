//! Request guards, Laravel for Rust's stateless authentication (authentication.md, "Stateless
//! authentication"). AromaCare uses Passport's `auth:api` guard; this is the documented
//! equivalent for bearer tokens.

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::actions::admin_auth;
use crate::models::User;

/// `Authorization: Bearer <token>` for `/api/admin`. Tokens come from
/// `POST /api/admin/auth/login`; only their SHA-256 is stored (`personal_access_tokens`).
///
/// Returning `None` makes `Authenticate::via::<AdminTokens>()` answer `401`.
#[singleton]
pub struct AdminTokens;

impl RequestGuard for AdminTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        admin_auth::user_for_token(token).await
    }
}
