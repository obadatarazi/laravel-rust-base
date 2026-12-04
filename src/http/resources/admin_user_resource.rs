use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::admin_auth::{IssuedSession, IssuedToken};
use crate::models::{Role, User};

/// The signed-in admin, AromaCare's `UserResource` (Details) + `me/roles`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminUserResource {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub is_admin: bool,
    pub active: bool,
    pub two_factor_enabled: bool,
    /// Role codes, such as `SUPER_ADMIN`.
    pub roles: Vec<String>,
    /// Every permission name the user holds (a super admin holds all of them).
    pub permissions: Vec<String>,
}

impl AdminUserResource {
    pub fn make(user: &User, roles: Vec<String>, permissions: Vec<String>) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            is_admin: user.is_admin,
            active: user.active,
            two_factor_enabled: user.two_factor_enabled(),
            roles,
            permissions,
        }
    }
}

/// Login, refresh, or 2FA-challenge result. `token` / `refreshToken` are null when a 2FA
/// challenge is required; `challengeToken` is null when a session was issued.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminTokenResource {
    pub user: AdminUserResource,
    /// Send as `Authorization: Bearer <token>`. Shown once; only its hash is stored.
    pub token: Option<String>,
    pub refresh_token: Option<String>,
    pub token_type: &'static str,
    pub expires_at: Option<Timestamp>,
    pub refresh_expires_at: Option<Timestamp>,
    pub two_factor_required: bool,
    pub challenge_token: Option<String>,
    pub challenge_expires_at: Option<Timestamp>,
}

impl AdminTokenResource {
    pub fn session(user: AdminUserResource, session: &IssuedSession) -> Self {
        Self {
            user,
            token: Some(session.access.plain.clone()),
            refresh_token: Some(session.refresh.plain.clone()),
            token_type: "Bearer",
            expires_at: Some(session.access.expires_at),
            refresh_expires_at: Some(session.refresh.expires_at),
            two_factor_required: false,
            challenge_token: None,
            challenge_expires_at: None,
        }
    }

    pub fn challenge(user: AdminUserResource, challenge: &IssuedToken) -> Self {
        Self {
            user,
            token: None,
            refresh_token: None,
            token_type: "Bearer",
            expires_at: None,
            refresh_expires_at: None,
            two_factor_required: true,
            challenge_token: Some(challenge.plain.clone()),
            challenge_expires_at: Some(challenge.expires_at),
        }
    }
}

/// `POST /api/admin/auth/logout` and logout-everywhere.
#[derive(Debug, Serialize)]
pub struct LogoutResource {
    pub revoked: bool,
}

/// Role row for admin role-management endpoints.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleResource {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub protected: bool,
    pub permissions: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl RoleResource {
    pub fn make(role: &Role, permissions: Vec<String>) -> Self {
        Self {
            id: role.id,
            code: role.code.clone(),
            name: role.name.clone(),
            protected: role.is_protected(),
            permissions,
            created_at: role.created_at,
            updated_at: role.updated_at,
        }
    }
}

/// 2FA setup payload. The secret, otpauth URI, and recovery codes are shown once.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TwoFactorSetupResource {
    pub secret: String,
    pub otpauth_url: String,
    pub recovery_codes: Vec<String>,
}

/// Fresh recovery codes, shown once.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryCodesResource {
    pub recovery_codes: Vec<String>,
}

/// Password-reset request always returns the same message (no account enumeration).
#[derive(Debug, Serialize)]
pub struct PasswordResetRequestedResource {
    pub sent: bool,
}
