//! Docs for `/api/admin/auth/*` (`../admin/auth.rs`).

use api_openapi::{Group, Module, Operation, Success};

use crate::http::docs::errors::LOGIN_OPERATION;
use crate::http::docs::schemas::{
    ADMIN_TOKEN, ADMIN_USER, CHANGE_PASSWORD, CONFIRM_TWO_FACTOR, DISABLE_TWO_FACTOR, FORGOT_PASSWORD, LOGIN, LOGOUT,
    PASSWORD_RESET_REQUESTED, RECOVERY_CODES, REFRESH, REGENERATE_RECOVERY, RESET_PASSWORD, TWO_FACTOR_CHALLENGE,
    TWO_FACTOR_SETUP,
};

fn one(status: u16, description: &'static str, schema: &'static api_openapi::Schema) -> Success {
    Success::One {
        status,
        description,
        schema,
        group: Group::Details,
    }
}

pub fn module() -> Module {
    Module::new(
        "Auth",
        "Admin sign-in with short-lived access tokens and rotating refresh tokens. Copy `data.token` from login (or the 2FA challenge) into Swagger UI's Authorize button. If `twoFactorRequired` is true, call the challenge endpoint first. Do not treat Authorize as protection for /docs itself.",
    )
    .operation(
        Operation::post("/api/admin/auth/login", LOGIN_OPERATION, one(200, "Signed in, or a 2FA challenge when two-factor is enabled.", &ADMIN_TOKEN))
            .summary("Log in")
            .description("Email + password of an active admin. Without 2FA: access token, refresh token, and expiry metadata. With 2FA enabled: twoFactorRequired and a short-lived challengeToken; no usable access or refresh tokens until POST /api/admin/auth/two-factor/challenge. Wrong email or password: 401 with one message for both. A non-admin or inactive account: 403. 5 failures per email+IP per minute: 429 Retry-After (needs a working CACHE_STORE, typically database). Messages follow `x-locale`.")
            .body(&LOGIN)
            .admin(None)
            .public(),
    )
    .operation(
        Operation::post("/api/admin/auth/refresh", "admin.auth.refresh", one(200, "A new access and refresh token pair.", &ADMIN_TOKEN))
            .summary("Refresh tokens")
            .description("Rotate a valid refresh token into a new access + refresh pair. The previous refresh token is marked replaced. Reusing a replaced or revoked refresh token revokes the whole family and returns 401. The previous access token of that session is deleted.")
            .body(&REFRESH)
            .admin(None)
            .public(),
    )
    .operation(
        Operation::post("/api/admin/auth/password/forgot", "admin.auth.password.forgot", one(200, "Same success whether or not the email exists.", &PASSWORD_RESET_REQUESTED))
            .summary("Request password reset")
            .description("Always the same success body (no account enumeration). When an active admin has that email, a reset message is queued through the app mailer (`MAIL_MAILER`, log by default). The raw token is in the email (and therefore the log when using the log mailer), never in this JSON. Production needs a real mailer. Throttled.")
            .body(&FORGOT_PASSWORD)
            .admin(None)
            .public(),
    )
    .operation(
        Operation::post("/api/admin/auth/password/reset", "admin.auth.password.reset", one(200, "Password changed; every session revoked.", &LOGOUT))
            .summary("Confirm password reset")
            .description("Single-use, short-lived token from the email, plus email and a new 12+ character password (confirmed). On success the password is set and every access/refresh token is revoked. Invalid or expired token: 422.")
            .body(&RESET_PASSWORD)
            .admin(None)
            .public(),
    )
    .operation(
        Operation::post("/api/admin/auth/two-factor/challenge", "admin.auth.twoFactor.challenge", one(200, "Signed in after 2FA.", &ADMIN_TOKEN))
            .summary("Complete 2FA challenge")
            .description("Consume the login challengeToken with a valid TOTP or an unused recovery code. Issues access and refresh tokens. The challenge is single-use and short-lived.")
            .body(&TWO_FACTOR_CHALLENGE)
            .admin(None)
            .public(),
    )
    .operation(
        Operation::get("/api/admin/auth/me", "admin.auth.me", one(200, "The signed-in admin.", &ADMIN_USER))
            .summary("Who am I")
            .description("The token's admin with their role codes, every permission they hold (a super admin holds all), and whether 2FA is enabled.")
            .admin(None),
    )
    .operation(
        Operation::post("/api/admin/auth/logout", "admin.auth.logout", one(200, "This session was revoked.", &LOGOUT))
            .summary("Log out")
            .description("Revokes the access token this request used and the refresh token tied to it. Other sessions stay valid.")
            .admin(None),
    )
    .operation(
        Operation::post("/api/admin/auth/logout-everywhere", "admin.auth.logoutEverywhere", one(200, "Every session was revoked.", &LOGOUT))
            .summary("Log out everywhere")
            .description("Revokes every access token, refresh token, and outstanding login challenge for this user, including the current session.")
            .admin(None),
    )
    .operation(
        Operation::post("/api/admin/auth/password", "admin.auth.password", one(200, "Password changed; every session revoked.", &LOGOUT))
            .summary("Change password")
            .description("Current password plus a new 12+ character password (confirmed). On success every session is revoked; the client must log in again.")
            .body(&CHANGE_PASSWORD)
            .admin(None),
    )
    .operation(
        Operation::post("/api/admin/auth/two-factor/setup", "admin.auth.twoFactor.setup", one(200, "Secret, otpauth URI, and recovery codes (once).", &TWO_FACTOR_SETUP))
            .summary("Start 2FA setup")
            .description("Returns a TOTP secret and otpauth:// URI to add in an authenticator app, plus one-time recovery codes. 2FA is not required at login until confirm. Already enabled: 422.")
            .admin(None),
    )
    .operation(
        Operation::post("/api/admin/auth/two-factor/confirm", "admin.auth.twoFactor.confirm", one(200, "2FA is now required at login.", &ADMIN_USER))
            .summary("Confirm 2FA")
            .description("Prove a valid TOTP from the pending secret. After this, login issues a challenge instead of tokens.")
            .body(&CONFIRM_TWO_FACTOR)
            .admin(None),
    )
    .operation(
        Operation::post("/api/admin/auth/two-factor/disable", "admin.auth.twoFactor.disable", one(200, "2FA is off.", &ADMIN_USER))
            .summary("Disable 2FA")
            .description("Current password plus a valid TOTP or recovery code. Clears the secret and remaining recovery codes.")
            .body(&DISABLE_TWO_FACTOR)
            .admin(None),
    )
    .operation(
        Operation::post("/api/admin/auth/two-factor/recovery-codes", "admin.auth.twoFactor.recoveryCodes", one(200, "New recovery codes, shown once.", &RECOVERY_CODES))
            .summary("Regenerate recovery codes")
            .description("Current password required. Invalidates unused previous codes.")
            .body(&REGENERATE_RECOVERY)
            .admin(None),
    )
}
