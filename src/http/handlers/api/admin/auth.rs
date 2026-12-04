//! `/api/admin/auth/*`: login, refresh, 2FA, password, logout.

use laravel::config::Section;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::actions::admin_auth::{self, LoginOutcome};
use crate::config::services::AdminApi;
use crate::http::api_base::{self, ApiResponse};
use crate::http::requests::admin::{
    ChangePasswordRequest, ConfirmTwoFactorRequest, DisableTwoFactorRequest, ForgotPasswordRequest, LoginRequest,
    RefreshRequest, RegenerateRecoveryCodesRequest, ResetPasswordRequest, TwoFactorChallengeRequest,
};
use crate::http::resources::{
    AdminTokenResource, AdminUserResource, LogoutResource, PasswordResetRequestedResource, RecoveryCodesResource,
    TwoFactorSetupResource,
};
use crate::i18n;
use crate::models::User;

/// Failed logins allowed per email and IP address per minute (rate-limiting.md, "Counting only
/// some attempts"). The 6th gets `429`. The same store (`CACHE_STORE`, default `database`) is used.
const FAILED_LOGINS_PER_MINUTE: u32 = 5;

const RESET_ATTEMPTS_PER_MINUTE: u32 = 5;

/// `POST /api/admin/auth/login`: email + password → session or 2FA challenge.
pub async fn login(
    admin: Section<AdminApi>,
    login: ValidRequest<LoginRequest>,
) -> laravel::Result<Json<ApiResponse<AdminTokenResource>>> {
    let limit = Limit::per_minute(FAILED_LOGINS_PER_MINUTE);
    let key = format!("admin-login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    let outcome = match admin_auth::login(&login.email, &login.password, &admin).await {
        Ok(outcome) => outcome,
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            return Err(error);
        }
    };

    rate_limit::clear(&key).await?;

    Ok(api_base::ok(token_resource(outcome).await?))
}

/// `POST /api/admin/auth/refresh`: rotate a refresh token into a new access + refresh pair.
pub async fn refresh(
    admin: Section<AdminApi>,
    input: ValidRequest<RefreshRequest>,
) -> laravel::Result<Json<ApiResponse<AdminTokenResource>>> {
    let (user, session) = admin_auth::refresh_session(&input.refresh_token, &admin).await?;
    let (roles, permissions) = admin_auth::roles_and_permissions(&user).await?;

    Ok(api_base::ok(AdminTokenResource::session(
        AdminUserResource::make(&user, roles, permissions),
        &session,
    )))
}

/// `GET /api/admin/auth/me`: the signed-in admin with roles and permissions.
pub async fn me(user: Authenticated<User>) -> laravel::Result<Json<ApiResponse<AdminUserResource>>> {
    let (roles, permissions) = admin_auth::roles_and_permissions(&user).await?;

    Ok(api_base::ok(AdminUserResource::make(&user, roles, permissions)))
}

/// `POST /api/admin/auth/logout`: revoke this access token and its refresh token.
pub async fn logout(request: Request) -> laravel::Result<Json<ApiResponse<LogoutResource>>> {
    let revoked = match request.bearer_token() {
        Some(token) => admin_auth::revoke_token(token).await?,
        None => false,
    };

    Ok(Json(
        ApiResponse::new(LogoutResource { revoked }).with_message(i18n::trans("auth.logged_out")),
    ))
}

/// `POST /api/admin/auth/logout-everywhere`: revoke every session for this user.
pub async fn logout_everywhere(user: Authenticated<User>) -> laravel::Result<Json<ApiResponse<LogoutResource>>> {
    admin_auth::revoke_all_sessions(&user).await?;

    Ok(Json(
        ApiResponse::new(LogoutResource { revoked: true }).with_message(i18n::trans("auth.logged_out_everywhere")),
    ))
}

/// `POST /api/admin/auth/password`: change password and revoke every session.
pub async fn change_password(
    user: Authenticated<User>,
    input: ValidRequest<ChangePasswordRequest>,
) -> laravel::Result<Json<ApiResponse<LogoutResource>>> {
    admin_auth::change_password((*user).clone(), &input.current_password, &input.password).await?;

    Ok(Json(
        ApiResponse::new(LogoutResource { revoked: true }).with_message(i18n::trans("auth.password_changed")),
    ))
}

/// `POST /api/admin/auth/password/forgot`: always the same success (no account enumeration).
pub async fn forgot_password(
    admin: Section<AdminApi>,
    input: ValidRequest<ForgotPasswordRequest>,
) -> laravel::Result<Json<ApiResponse<PasswordResetRequestedResource>>> {
    throttle_reset(&input.email, input.request().ip()).await?;
    admin_auth::request_password_reset(&input.email, &admin).await?;

    Ok(Json(
        ApiResponse::new(PasswordResetRequestedResource { sent: true }).with_message(i18n::trans("auth.reset_sent")),
    ))
}

/// `POST /api/admin/auth/password/reset`: set a new password and revoke every session.
pub async fn reset_password(
    input: ValidRequest<ResetPasswordRequest>,
) -> laravel::Result<Json<ApiResponse<LogoutResource>>> {
    throttle_reset(&input.email, input.request().ip()).await?;
    admin_auth::confirm_password_reset(&input.email, &input.token, &input.password).await?;

    Ok(Json(
        ApiResponse::new(LogoutResource { revoked: true }).with_message(i18n::trans("auth.password_reset")),
    ))
}

/// `POST /api/admin/auth/two-factor/setup`: secret + otpauth URI + recovery codes (once).
pub async fn two_factor_setup(user: Authenticated<User>) -> laravel::Result<Json<ApiResponse<TwoFactorSetupResource>>> {
    let (_, secret, otpauth_url, recovery_codes) = admin_auth::start_two_factor_setup((*user).clone()).await?;

    Ok(api_base::ok(TwoFactorSetupResource {
        secret,
        otpauth_url,
        recovery_codes,
    }))
}

/// `POST /api/admin/auth/two-factor/confirm`.
pub async fn two_factor_confirm(
    user: Authenticated<User>,
    input: ValidRequest<ConfirmTwoFactorRequest>,
) -> laravel::Result<Json<ApiResponse<AdminUserResource>>> {
    let user = admin_auth::confirm_two_factor((*user).clone(), &input.code).await?;
    let (roles, permissions) = admin_auth::roles_and_permissions(&user).await?;

    Ok(Json(
        ApiResponse::new(AdminUserResource::make(&user, roles, permissions))
            .with_message(i18n::trans("auth.two_factor_enabled")),
    ))
}

/// `POST /api/admin/auth/two-factor/disable`.
pub async fn two_factor_disable(
    user: Authenticated<User>,
    input: ValidRequest<DisableTwoFactorRequest>,
) -> laravel::Result<Json<ApiResponse<AdminUserResource>>> {
    let user = admin_auth::disable_two_factor(
        (*user).clone(),
        &input.password,
        input.code.as_deref(),
        input.recovery_code.as_deref(),
    )
    .await?;
    let (roles, permissions) = admin_auth::roles_and_permissions(&user).await?;

    Ok(Json(
        ApiResponse::new(AdminUserResource::make(&user, roles, permissions))
            .with_message(i18n::trans("auth.two_factor_disabled")),
    ))
}

/// `POST /api/admin/auth/two-factor/recovery-codes`.
pub async fn two_factor_recovery_codes(
    user: Authenticated<User>,
    input: ValidRequest<RegenerateRecoveryCodesRequest>,
) -> laravel::Result<Json<ApiResponse<RecoveryCodesResource>>> {
    let recovery_codes = admin_auth::regenerate_recovery_codes(&user, &input.password).await?;

    Ok(api_base::ok(RecoveryCodesResource { recovery_codes }))
}

/// `POST /api/admin/auth/two-factor/challenge`: finish login after 2FA.
pub async fn two_factor_challenge(
    admin: Section<AdminApi>,
    input: ValidRequest<TwoFactorChallengeRequest>,
) -> laravel::Result<Json<ApiResponse<AdminTokenResource>>> {
    let (user, session) = admin_auth::complete_two_factor_challenge(
        &input.challenge_token,
        input.code.as_deref(),
        input.recovery_code.as_deref(),
        &admin,
    )
    .await?;
    let (roles, permissions) = admin_auth::roles_and_permissions(&user).await?;

    Ok(api_base::ok(AdminTokenResource::session(
        AdminUserResource::make(&user, roles, permissions),
        &session,
    )))
}

async fn token_resource(outcome: LoginOutcome) -> laravel::Result<AdminTokenResource> {
    match outcome {
        LoginOutcome::Session { user, session } => {
            let (roles, permissions) = admin_auth::roles_and_permissions(&user).await?;
            Ok(AdminTokenResource::session(
                AdminUserResource::make(&user, roles, permissions),
                &session,
            ))
        }
        LoginOutcome::Challenge { user, challenge } => {
            let (roles, permissions) = admin_auth::roles_and_permissions(&user).await?;
            Ok(AdminTokenResource::challenge(
                AdminUserResource::make(&user, roles, permissions),
                &challenge,
            ))
        }
    }
}

async fn throttle_reset(email: &str, ip: impl std::fmt::Display) -> laravel::Result<()> {
    let limit = Limit::per_minute(RESET_ATTEMPTS_PER_MINUTE);
    let key = format!("admin-password-reset:{email}|{ip}");
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    Ok(())
}
