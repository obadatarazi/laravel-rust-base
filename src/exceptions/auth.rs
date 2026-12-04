//! Admin auth failures, AromaCare's `UnauthorizedException` / spatie `UnauthorizedException`.
//!
//! Each variant has its HTTP status (`#[derive(Status)]`, errors.md "Errors with their own
//! status") and a translation key. `crate::exceptions` renders `{ "success": false, "error":
//! <translated message> }` in the request's language.

use laravel::errors::Status;

#[derive(Debug, thiserror::Error, Status)]
pub enum AuthError {
    /// Wrong email or password, or no such user. One message for both, so the API does not
    /// reveal which emails have accounts. AromaCare: 401 `exceptions.email_password_invalid`.
    #[error("These credentials do not match our records.")]
    #[status(401)]
    InvalidCredentials,

    /// A real user who is not an admin. AromaCare: 403 `exceptions.only_admin`.
    #[error("Only admin users may use the admin API.")]
    #[status(403)]
    NotAdmin,

    /// An admin whose account is switched off (`users.active = false`).
    #[error("This admin account is inactive.")]
    #[status(403)]
    Inactive,

    /// Signed in, but no role grants the permission. AromaCare (spatie): 403 "User does not have
    /// the right permissions."
    #[error("You do not have permission to do this.")]
    #[status(403)]
    MissingPermission,

    /// Refresh, challenge, or similar token is missing, expired, or already used.
    #[error("This token is invalid or has expired.")]
    #[status(401)]
    InvalidToken,

    /// Wrong TOTP or recovery code.
    #[error("The two-factor code is invalid.")]
    #[status(401)]
    InvalidTwoFactor,

    /// 2FA is already confirmed, or setup has not been confirmed yet.
    #[error("Two-factor authentication is already enabled.")]
    #[status(422)]
    TwoFactorAlreadyEnabled,

    #[error("Two-factor authentication is not enabled.")]
    #[status(422)]
    TwoFactorNotEnabled,

    /// Current password did not match on change-password or disable-2FA.
    #[error("The current password is incorrect.")]
    #[status(422)]
    CurrentPassword,

    /// Password reset token is missing, expired, or already used.
    #[error("This password reset token is invalid or has expired.")]
    #[status(422)]
    ResetTokenInvalid,

    /// A protected or system role cannot be deleted or stripped of its meaning.
    #[error("This role is protected and cannot be changed that way.")]
    #[status(422)]
    ProtectedRole,

    /// Would leave the app with no active super admin.
    #[error("The last super admin cannot be removed.")]
    #[status(422)]
    LastSuperAdmin,
}

impl AuthError {
    /// The `lang/<code>.json` key of the message clients see.
    pub fn key(&self) -> &'static str {
        match self {
            Self::InvalidCredentials => "auth.failed",
            Self::NotAdmin => "auth.only_admin",
            Self::Inactive => "auth.inactive",
            Self::MissingPermission => "auth.forbidden",
            Self::InvalidToken => "auth.token",
            Self::InvalidTwoFactor => "auth.two_factor",
            Self::TwoFactorAlreadyEnabled => "auth.two_factor_already",
            Self::TwoFactorNotEnabled => "auth.two_factor_missing",
            Self::CurrentPassword => "auth.current_password",
            Self::ResetTokenInvalid => "auth.reset_token",
            Self::ProtectedRole => "auth.protected_role",
            Self::LastSuperAdmin => "auth.last_super_admin",
        }
    }
}
