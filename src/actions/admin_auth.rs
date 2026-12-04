//! Admin login, tokens, password reset, 2FA, and permission checks.
//!
//! Built only from documented Laravel for Rust pieces:
//!
//! - passwords: `laravel::hash::{check, make, needs_rehash}` (hashing.md);
//! - tokens: `laravel::str::random` (strings.md), stored as a SHA-256 hash and read back by the
//!   request guard in `crate::http::guards` (authentication.md, "Stateless authentication");
//! - cache: `laravel::cache` for permission snapshots and password-reset tokens (cache.md);
//! - mail: `mail::to(..).queue` through the app's email factories (mail.md, passwords.md);
//! - encryption: `Encrypted<String>` for TOTP secrets (encryption.md).
//!
//! TOTP itself uses the `totp-rs` crate at the app level, not a Laravel API.

use laravel::cache;
use laravel::hash::{self, Password};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};
use totp_rs::{Builder, Secret};

use crate::actions::email;
use crate::config::services::AdminApi;
use crate::constant::{Permission, RoleCode};
use crate::exceptions::AuthError;
use crate::factories::email::{AdminPasswordResetEmail, SendAdminPasswordResetEmailFactory};
use crate::http::api_base::BulkDeleteResult;
use crate::models::{
    AuthChallenge, PersonalAccessToken, RefreshToken, Role, RolePermission, TwoFactorRecoveryCode, User,
};

/// `personal_access_tokens.name` for tokens issued by login or refresh.
pub const TOKEN_NAME: &str = "admin-api";

/// Length of the plain token the client gets (letters and digits).
const TOKEN_LENGTH: usize = 64;

/// How many unused recovery codes are issued when 2FA is set up or codes are regenerated.
const RECOVERY_CODE_COUNT: usize = 8;

const PERMISSION_CACHE_TTL_MINUTES: i64 = 5;
const RESET_RESEND_SECONDS: i64 = 60;

const CHALLENGE_TWO_FACTOR: &str = "two_factor";

/// A token just issued. `plain` is shown to the client once and never stored.
#[derive(Debug, Clone)]
pub struct IssuedToken {
    pub plain: String,
    pub expires_at: Timestamp,
}

/// Access + refresh pair for one login or rotation.
#[derive(Debug, Clone)]
pub struct IssuedSession {
    pub access: IssuedToken,
    pub refresh: IssuedToken,
}

/// Result of a successful email+password check.
#[derive(Debug)]
pub enum LoginOutcome {
    /// 2FA is not enabled: usable access and refresh tokens.
    Session { user: User, session: IssuedSession },
    /// 2FA is enabled: a short-lived challenge, no access or refresh tokens yet.
    Challenge { user: User, challenge: IssuedToken },
}

/// What is stored for a token: its SHA-256, hex encoded (64 characters).
pub fn hash_token(plain: &str) -> String {
    hex::encode(Sha256::digest(plain.as_bytes()))
}

fn permission_cache_key(user_id: i64) -> String {
    format!("admin-auth:perms:{user_id}")
}

fn reset_token_key(hash: &str) -> String {
    format!("admin-auth:password-reset-token:{hash}")
}

fn reset_email_key(email: &str) -> String {
    format!("admin-auth:password-reset-email:{email}")
}

fn reset_sent_key(email: &str) -> String {
    format!("admin-auth:password-reset-sent:{email}")
}

/// Check the email and password of an admin. Issues a session, or a 2FA challenge when enabled.
pub async fn login(email: &str, password: &Password, admin: &AdminApi) -> laravel::Result<LoginOutcome> {
    let Some(mut user) = User::first_where(User::email.eq(email)).await? else {
        // Spend the same bcrypt work as a real check, so an unknown email fails as slowly as a
        // wrong password (the docs' `Auth::attempt` does the same).
        let _ = hash::make(password).await;

        return Err(AuthError::InvalidCredentials.into());
    };

    if !hash::check(password, &user.password).await {
        return Err(AuthError::InvalidCredentials.into());
    }

    if hash::needs_rehash(&user.password) {
        let password = hash::make(password).await?;
        update!(user { password }).await?;
    }

    ensure_can_use_admin(&user)?;

    if user.two_factor_enabled() {
        let challenge = issue_challenge(&user, CHALLENGE_TWO_FACTOR, admin.challenge_ttl_minutes).await?;

        return Ok(LoginOutcome::Challenge { user, challenge });
    }

    let session = issue_session(&user, admin).await?;

    Ok(LoginOutcome::Session { user, session })
}

/// 403 unless `user` is an active admin.
pub fn ensure_can_use_admin(user: &User) -> laravel::Result<()> {
    if !user.is_admin {
        return Err(AuthError::NotAdmin.into());
    }

    if !user.active {
        return Err(AuthError::Inactive.into());
    }

    Ok(())
}

/// Store a new access token for `user` and return the plain value.
pub async fn issue_token(user: &User, ttl_minutes: u64) -> laravel::Result<IssuedToken> {
    let plain = laravel::str::random(TOKEN_LENGTH);
    let expires_at: Timestamp = laravel::now().plus((ttl_minutes as i64).minutes()).into();

    create!(PersonalAccessToken {
        user_id: user.id,
        name: TOKEN_NAME,
        token: hash_token(&plain),
        expires_at,
    })
    .await?;

    Ok(IssuedToken { plain, expires_at })
}

/// Issue a linked access + refresh pair. The refresh token shares a new family.
pub async fn issue_session(user: &User, admin: &AdminApi) -> laravel::Result<IssuedSession> {
    issue_session_in_family(user, admin, &laravel::str::random(TOKEN_LENGTH), None).await
}

async fn issue_session_in_family(
    user: &User,
    admin: &AdminApi,
    family: &str,
    replaced: Option<&RefreshToken>,
) -> laravel::Result<IssuedSession> {
    let access = issue_token(user, admin.access_token_ttl_minutes).await?;
    let access_row = PersonalAccessToken::first_where(PersonalAccessToken::token.eq(hash_token(&access.plain)))
        .await?
        .expect("just created");

    let refresh_plain = laravel::str::random(TOKEN_LENGTH);
    let refresh_expires: Timestamp = laravel::now()
        .plus((admin.refresh_token_ttl_minutes as i64).minutes())
        .into();

    let created = create!(RefreshToken {
        user_id: user.id,
        token: hash_token(&refresh_plain),
        family,
        access_token_id: Some(access_row.id),
        expires_at: refresh_expires,
    })
    .await?;

    if let Some(previous) = replaced {
        let mut previous = RefreshToken::find(previous.id).await?.expect("refresh row");
        let now: Timestamp = laravel::now().into();
        update!(previous {
            replaced_at: Some(now),
            replaced_by_id: Some(created.id)
        })
        .await?;
    }

    Ok(IssuedSession {
        access,
        refresh: IssuedToken {
            plain: refresh_plain,
            expires_at: refresh_expires,
        },
    })
}

/// Rotate a valid refresh token. Reuse of a replaced or revoked token revokes the family.
pub async fn refresh_session(plain: &str, admin: &AdminApi) -> laravel::Result<(User, IssuedSession)> {
    let Some(existing) = RefreshToken::first_where(RefreshToken::token.eq(hash_token(plain))).await? else {
        return Err(AuthError::InvalidToken.into());
    };

    if existing.revoked_at.is_some() || existing.replaced_at.is_some() {
        revoke_refresh_family(&existing.family).await?;

        return Err(AuthError::InvalidToken.into());
    }

    if existing.expires_at.is_past() {
        return Err(AuthError::InvalidToken.into());
    }

    let Some(user) = User::find(existing.user_id).await? else {
        return Err(AuthError::InvalidToken.into());
    };

    ensure_can_use_admin(&user)?;

    if let Some(access_id) = existing.access_token_id {
        let _ = PersonalAccessToken::query()
            .filter(PersonalAccessToken::id.eq(access_id))
            .delete()
            .await?;
    }

    let session = issue_session_in_family(&user, admin, &existing.family, Some(&existing)).await?;

    Ok((user, session))
}

/// The user a plain access token belongs to, if the token exists and has not expired.
pub async fn user_for_token(plain: &str) -> laravel::Result<Option<User>> {
    let Some(token) = PersonalAccessToken::first_where(PersonalAccessToken::token.eq(hash_token(plain))).await? else {
        return Ok(None);
    };

    if token.expires_at.is_past() {
        return Ok(None);
    }

    User::find(token.user_id).await
}

/// Revoke one access token and the refresh token that points at it (logout of this session).
pub async fn revoke_token(plain: &str) -> laravel::Result<bool> {
    let hash = hash_token(plain);
    let Some(token) = PersonalAccessToken::first_where(PersonalAccessToken::token.eq(hash.as_str())).await? else {
        return Ok(false);
    };

    let now: Timestamp = laravel::now().into();
    let refresh_rows = RefreshToken::query()
        .filter(RefreshToken::access_token_id.eq(token.id))
        .get()
        .await?;

    for mut refresh in refresh_rows {
        if refresh.revoked_at.is_none() {
            update!(refresh { revoked_at: Some(now) }).await?;
        }
    }

    let deleted = PersonalAccessToken::query()
        .filter(PersonalAccessToken::id.eq(token.id))
        .delete()
        .await?;

    Ok(deleted > 0)
}

/// Revoke every access token, refresh token, and login challenge for `user`.
pub async fn revoke_all_sessions(user: &User) -> laravel::Result<()> {
    PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .delete()
        .await?;

    let now: Timestamp = laravel::now().into();
    let refresh_rows = RefreshToken::query()
        .filter(RefreshToken::user_id.eq(user.id))
        .filter(RefreshToken::revoked_at.is_null())
        .get()
        .await?;

    for mut refresh in refresh_rows {
        update!(refresh { revoked_at: Some(now) }).await?;
    }

    AuthChallenge::query()
        .filter(AuthChallenge::user_id.eq(user.id))
        .delete()
        .await?;

    Ok(())
}

async fn revoke_refresh_family(family: &str) -> laravel::Result<()> {
    let now: Timestamp = laravel::now().into();
    let rows = RefreshToken::query()
        .filter(RefreshToken::family.eq(family))
        .get()
        .await?;

    for mut row in rows {
        if let Some(access_id) = row.access_token_id {
            let _ = PersonalAccessToken::query()
                .filter(PersonalAccessToken::id.eq(access_id))
                .delete()
                .await?;
        }

        if row.revoked_at.is_none() {
            update!(row { revoked_at: Some(now) }).await?;
        }
    }

    Ok(())
}

/// Delete expired access tokens, refresh tokens, and login challenges.
pub async fn prune_expired_tokens() -> laravel::Result<u64> {
    let mut deleted = PersonalAccessToken::query()
        .filter(PersonalAccessToken::expires_at.lt(laravel::now()))
        .delete()
        .await?;

    deleted += RefreshToken::query()
        .filter(RefreshToken::expires_at.lt(laravel::now()))
        .delete()
        .await?;

    deleted += AuthChallenge::query()
        .filter(AuthChallenge::expires_at.lt(laravel::now()))
        .delete()
        .await?;

    Ok(deleted)
}

/// Forget the cached permission snapshot for `user`. Call this after role or permission changes.
pub async fn forget_permission_cache(user_id: i64) -> laravel::Result<()> {
    cache::forget(&permission_cache_key(user_id)).await?;

    Ok(())
}

/// Forget cached permissions for every user who currently holds `role`.
pub async fn forget_permission_cache_for_role(role: &Role) -> laravel::Result<()> {
    let users = role.users().get().await?;

    for user in users {
        forget_permission_cache(user.id).await?;
    }

    Ok(())
}

async fn cached_roles_and_permissions(user: &User) -> laravel::Result<(Vec<String>, Vec<String>)> {
    let cached: (Vec<String>, Vec<String>) = cache::remember(
        &permission_cache_key(user.id),
        PERMISSION_CACHE_TTL_MINUTES.minutes(),
        async || load_roles_and_permissions(user).await,
    )
    .await?;

    Ok(cached)
}

async fn load_roles_and_permissions(user: &User) -> laravel::Result<(Vec<String>, Vec<String>)> {
    let roles = user.roles().get().await?;
    let codes = roles.iter().map(|role| role.code.clone()).collect();

    if roles.iter().any(is_super_admin) {
        return Ok((codes, Permission::all()));
    }

    let role_ids: Vec<i64> = roles.iter().map(|role| role.id).collect();

    let mut names: Vec<String> = RolePermission::query()
        .filter(RolePermission::role_id.is_in(&role_ids))
        .get()
        .await?
        .into_iter()
        .map(|row| row.permission)
        .collect();

    names.sort();
    names.dedup();

    Ok((codes, names))
}

/// Whether `user` holds `permission` or one that satisfies it through any of their roles. A
/// `SUPER_ADMIN` role grants everything. Does not look at `is_admin` / `active`; the policy does.
pub async fn has_permission(user: &User, permission: Permission) -> laravel::Result<bool> {
    let (codes, names) = cached_roles_and_permissions(user).await?;

    if codes.iter().any(|code| code == RoleCode::SuperAdmin.code()) {
        return Ok(true);
    }

    Ok(permission
        .satisfied_by()
        .iter()
        .any(|name| names.iter().any(|held| held == name)))
}

/// `(role codes, permission names)` of `user`, for `GET /api/admin/auth/me`.
pub async fn roles_and_permissions(user: &User) -> laravel::Result<(Vec<String>, Vec<String>)> {
    cached_roles_and_permissions(user).await
}

/// The `SUPER_ADMIN` role, created on first use. Always treated as protected.
pub async fn super_admin_role() -> laravel::Result<Role> {
    let code = RoleCode::SuperAdmin.code();

    if let Some(mut role) = Role::first_where(Role::code.eq(code)).await? {
        if !role.protected {
            update!(role { protected: true }).await?;
        }

        return Ok(role);
    }

    create!(Role {
        code,
        name: RoleCode::SuperAdmin.name(),
        protected: true
    })
    .await
}

/// Make `user` an active admin with the `SUPER_ADMIN` role (idempotent).
pub async fn make_super_admin(mut user: User) -> laravel::Result<User> {
    if !user.is_admin || !user.active {
        update!(user {
            is_admin: true,
            active: true
        })
        .await?;
    }

    let role = super_admin_role().await?;

    if !user.roles().query().filter(Role::id.eq(role.id)).exists().await? {
        user.roles().attach(&role).await?;
    }

    forget_permission_cache(user.id).await?;

    Ok(user)
}

pub fn is_super_admin(role: &Role) -> bool {
    role.code == RoleCode::SuperAdmin.code()
}

pub async fn user_is_super_admin(user: &User) -> laravel::Result<bool> {
    Ok(user.roles().get().await?.iter().any(is_super_admin))
}

async fn active_super_admin_count() -> laravel::Result<u64> {
    let role = super_admin_role().await?;

    role.users()
        .query()
        .filter(User::is_admin.eq(true))
        .filter(User::active.eq(true))
        .count()
        .await
}

/// Refuse if this would leave the app with no active super admin.
pub async fn ensure_not_last_super_admin(user: &User) -> laravel::Result<()> {
    if user_is_super_admin(user).await? && active_super_admin_count().await? <= 1 {
        return Err(AuthError::LastSuperAdmin.into());
    }

    Ok(())
}

async fn issue_challenge(user: &User, purpose: &str, ttl_minutes: u64) -> laravel::Result<IssuedToken> {
    AuthChallenge::query()
        .filter(AuthChallenge::user_id.eq(user.id))
        .filter(AuthChallenge::purpose.eq(purpose))
        .delete()
        .await?;

    let plain = laravel::str::random(TOKEN_LENGTH);
    let expires_at: Timestamp = laravel::now().plus((ttl_minutes as i64).minutes()).into();

    create!(AuthChallenge {
        user_id: user.id,
        token: hash_token(&plain),
        purpose,
        expires_at,
    })
    .await?;

    Ok(IssuedToken { plain, expires_at })
}

async fn find_challenge(plain: &str, purpose: &str) -> laravel::Result<AuthChallenge> {
    let Some(challenge) = AuthChallenge::first_where(AuthChallenge::token.eq(hash_token(plain))).await? else {
        return Err(AuthError::InvalidToken.into());
    };

    if challenge.purpose != purpose || challenge.expires_at.is_past() {
        let _ = AuthChallenge::query()
            .filter(AuthChallenge::id.eq(challenge.id))
            .delete()
            .await?;

        return Err(AuthError::InvalidToken.into());
    }

    Ok(challenge)
}

async fn delete_challenge(challenge: &AuthChallenge) -> laravel::Result<()> {
    AuthChallenge::query()
        .filter(AuthChallenge::id.eq(challenge.id))
        .delete()
        .await?;

    Ok(())
}

/// Finish a 2FA login: consume the challenge and issue a session if the code is valid.
pub async fn complete_two_factor_challenge(
    challenge_token: &str,
    code: Option<&str>,
    recovery_code: Option<&str>,
    admin: &AdminApi,
) -> laravel::Result<(User, IssuedSession)> {
    let challenge = find_challenge(challenge_token, CHALLENGE_TWO_FACTOR).await?;
    let Some(user) = User::find(challenge.user_id).await? else {
        return Err(AuthError::InvalidToken.into());
    };

    ensure_can_use_admin(&user)?;

    if !user.two_factor_enabled() {
        return Err(AuthError::TwoFactorNotEnabled.into());
    }

    let accepted = match (code, recovery_code) {
        (Some(code), _) if !code.is_empty() => totp_valid(&user, code)?,
        (_, Some(recovery)) if !recovery.is_empty() => consume_recovery_code(&user, recovery).await?,
        _ => false,
    };

    if !accepted {
        return Err(AuthError::InvalidTwoFactor.into());
    }

    delete_challenge(&challenge).await?;

    let session = issue_session(&user, admin).await?;

    Ok((user, session))
}

fn parse_secret(secret: &str) -> laravel::Result<Secret> {
    Secret::try_from_base32(secret).map_err(|error| std::io::Error::other(error.to_string()).into())
}

pub fn totp_valid(user: &User, code: &str) -> laravel::Result<bool> {
    let Some(secret) = user.two_factor_secret.as_ref() else {
        return Ok(false);
    };

    let totp = Builder::new()
        .with_secret(parse_secret(secret.as_str())?)
        .with_account_name(user.email.clone())
        .with_issuer(Some(laravel::config().app.name.clone()))
        .with_skew(1)
        .build()
        .map_err(|error| std::io::Error::other(error.to_string()))?;

    Ok(totp.check_current(code.trim()).is_some())
}

/// Begin 2FA setup: store a new encrypted secret (not yet confirmed) and return it once with
/// an `otpauth://` URI and fresh recovery codes.
pub async fn start_two_factor_setup(mut user: User) -> laravel::Result<(User, String, String, Vec<String>)> {
    if user.two_factor_enabled() {
        return Err(AuthError::TwoFactorAlreadyEnabled.into());
    }

    let issuer = laravel::config().app.name.clone();
    let totp = Builder::new()
        .with_account_name(user.email.clone())
        .with_issuer(Some(issuer))
        .with_skew(1)
        .build()
        .map_err(|error| std::io::Error::other(error.to_string()))?;

    let secret = totp.secret().to_base32();
    let otpauth = totp
        .to_url()
        .map_err(|error| std::io::Error::other(error.to_string()))?;

    update!(user {
        two_factor_secret: Some(secret.clone()),
        two_factor_confirmed_at: None::<Timestamp>
    })
    .await?;

    let codes = replace_recovery_codes(&user).await?;

    Ok((user, secret, otpauth, codes))
}

/// Confirm 2FA with a valid TOTP from the pending secret.
pub async fn confirm_two_factor(mut user: User, code: &str) -> laravel::Result<User> {
    if user.two_factor_enabled() {
        return Err(AuthError::TwoFactorAlreadyEnabled.into());
    }

    if user.two_factor_secret.is_none() {
        return Err(AuthError::TwoFactorNotEnabled.into());
    }

    if !totp_valid(&user, code)? {
        return Err(AuthError::InvalidTwoFactor.into());
    }

    let now: Timestamp = laravel::now().into();
    update!(user {
        two_factor_confirmed_at: Some(now)
    })
    .await?;

    Ok(user)
}

/// Disable 2FA after checking the current password and either a TOTP or a recovery code.
pub async fn disable_two_factor(
    mut user: User,
    password: &Password,
    code: Option<&str>,
    recovery_code: Option<&str>,
) -> laravel::Result<User> {
    if !hash::check(password, &user.password).await {
        return Err(AuthError::CurrentPassword.into());
    }

    if !user.two_factor_enabled() {
        return Err(AuthError::TwoFactorNotEnabled.into());
    }

    let accepted = match (code, recovery_code) {
        (Some(code), _) if !code.is_empty() => totp_valid(&user, code)?,
        (_, Some(recovery)) if !recovery.is_empty() => consume_recovery_code(&user, recovery).await?,
        _ => false,
    };

    if !accepted {
        return Err(AuthError::InvalidTwoFactor.into());
    }

    update!(user {
        two_factor_secret: None::<String>,
        two_factor_confirmed_at: None::<Timestamp>
    })
    .await?;

    TwoFactorRecoveryCode::query()
        .filter(TwoFactorRecoveryCode::user_id.eq(user.id))
        .delete()
        .await?;

    Ok(user)
}

/// Issue a new set of recovery codes (shown once). Invalidates unused old ones.
pub async fn regenerate_recovery_codes(user: &User, password: &Password) -> laravel::Result<Vec<String>> {
    if !hash::check(password, &user.password).await {
        return Err(AuthError::CurrentPassword.into());
    }

    if !user.two_factor_enabled() {
        return Err(AuthError::TwoFactorNotEnabled.into());
    }

    replace_recovery_codes(user).await
}

async fn replace_recovery_codes(user: &User) -> laravel::Result<Vec<String>> {
    TwoFactorRecoveryCode::query()
        .filter(TwoFactorRecoveryCode::user_id.eq(user.id))
        .delete()
        .await?;

    let mut plains = Vec::with_capacity(RECOVERY_CODE_COUNT);

    for _ in 0..RECOVERY_CODE_COUNT {
        let plain = format!(
            "{}-{}",
            laravel::str::random(4).to_uppercase(),
            laravel::str::random(4).to_uppercase()
        );
        create!(TwoFactorRecoveryCode {
            user_id: user.id,
            code_hash: hash_token(&normalize_recovery(&plain)),
        })
        .await?;
        plains.push(plain);
    }

    Ok(plains)
}

fn normalize_recovery(code: &str) -> String {
    code.chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .map(|character| character.to_ascii_uppercase())
        .collect()
}

async fn consume_recovery_code(user: &User, plain: &str) -> laravel::Result<bool> {
    let hash = hash_token(&normalize_recovery(plain));
    let Some(mut row) = TwoFactorRecoveryCode::query()
        .filter(TwoFactorRecoveryCode::user_id.eq(user.id))
        .filter(TwoFactorRecoveryCode::code_hash.eq(hash.as_str()))
        .first()
        .await?
    else {
        return Ok(false);
    };

    if row.used_at.is_some() {
        return Ok(false);
    }

    let now: Timestamp = laravel::now().into();
    update!(row { used_at: Some(now) }).await?;

    Ok(true)
}

/// Change the signed-in admin's password, then revoke every session (this one included).
pub async fn change_password(mut user: User, current: &Password, new_password: &Password) -> laravel::Result<User> {
    if !hash::check(current, &user.password).await {
        return Err(AuthError::CurrentPassword.into());
    }

    update!(user { password: new_password }).await?;
    revoke_all_sessions(&user).await?;

    Ok(user)
}

/// Start a password reset. Always succeeds with the same message; mail is queued only when an
/// active admin with that email exists. The raw token is never returned in the API body.
pub async fn request_password_reset(email: &str, admin: &AdminApi) -> laravel::Result<()> {
    let Some(user) = User::first_where(User::email.eq(email)).await? else {
        return Ok(());
    };

    if !user.is_admin || !user.active {
        return Ok(());
    }

    if cache::get::<bool>(&reset_sent_key(email)).await?.is_some() {
        return Ok(());
    }

    let plain = laravel::str::random(TOKEN_LENGTH);
    let hash = hash_token(&plain);
    let ttl = (admin.password_reset_ttl_minutes as i64).minutes();

    if let Some(previous) = cache::get::<String>(&reset_email_key(email)).await? {
        cache::forget(&reset_token_key(&previous)).await?;
    }

    cache::put(&reset_token_key(&hash), email, ttl).await?;
    cache::put(&reset_email_key(email), &hash, ttl).await?;
    cache::put(&reset_sent_key(email), true, RESET_RESEND_SECONDS.seconds()).await?;

    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    let reset_url = format!("{app_url}/reset-password/{plain}");

    email::queue(
        SendAdminPasswordResetEmailFactory,
        &user,
        AdminPasswordResetEmail {
            name: user.name.clone(),
            reset_url,
            expires_minutes: admin.password_reset_ttl_minutes,
        },
    )
    .await?;

    Ok(())
}

/// Confirm a password reset: set the new password and revoke every session.
pub async fn confirm_password_reset(email: &str, token: &str, new_password: &Password) -> laravel::Result<()> {
    let hash = hash_token(token);
    let Some(stored_email) = cache::get::<String>(&reset_token_key(&hash)).await? else {
        return Err(AuthError::ResetTokenInvalid.into());
    };

    if stored_email != email {
        return Err(AuthError::ResetTokenInvalid.into());
    }

    let Some(mut user) = User::first_where(User::email.eq(email)).await? else {
        return Err(AuthError::ResetTokenInvalid.into());
    };

    update!(user { password: new_password }).await?;
    revoke_all_sessions(&user).await?;

    cache::forget(&reset_token_key(&hash)).await?;
    cache::forget(&reset_email_key(email)).await?;
    cache::forget(&reset_sent_key(email)).await?;

    Ok(())
}

/// Create an admin user (no public self-registration). Password is hashed by `create!`.
pub async fn create_admin_user(
    name: &str,
    email: &str,
    password: &Password,
    is_admin: bool,
    active: bool,
    role_ids: &[i64],
) -> laravel::Result<User> {
    let mut user = create!(User {
        name,
        email,
        email_verified_at: laravel::now(),
        password,
        is_admin,
        active,
    })
    .await?;

    if !role_ids.is_empty() {
        assign_roles(&mut user, role_ids, true).await?;
    }

    forget_permission_cache(user.id).await?;

    Ok(user)
}

/// Replace or add roles for `user`. `replace` detaches roles not in `role_ids`.
pub async fn assign_roles(user: &mut User, role_ids: &[i64], replace: bool) -> laravel::Result<()> {
    let current = user.roles().get().await?;
    let was_super = current.iter().any(is_super_admin);

    let mut next = Vec::new();
    for id in role_ids {
        let Some(role) = Role::find(*id).await? else {
            return Err(std::io::Error::other("Unknown role.").into());
        };
        next.push(role);
    }

    let will_be_super = next.iter().any(is_super_admin);

    if was_super && !will_be_super {
        ensure_not_last_super_admin(user).await?;
    }

    if replace {
        for role in &current {
            if !role_ids.contains(&role.id) {
                user.roles().detach(role).await?;
            }
        }
    }

    for role in &next {
        if !current.iter().any(|held| held.id == role.id) {
            user.roles().attach(role).await?;
        }
    }

    forget_permission_cache(user.id).await?;

    Ok(())
}

pub async fn remove_role_from_user(user: &mut User, role: &Role) -> laravel::Result<()> {
    if is_super_admin(role) {
        ensure_not_last_super_admin(user).await?;
    }

    user.roles().detach(role).await?;
    forget_permission_cache(user.id).await?;

    Ok(())
}

/// Create a role. New roles are never `protected`.
pub async fn create_role(code: &str, name: &str, permissions: &[String]) -> laravel::Result<Role> {
    let code = code.trim().to_uppercase();

    if code == RoleCode::SuperAdmin.code() {
        return Err(AuthError::ProtectedRole.into());
    }

    ensure_known_permissions(permissions)?;

    let role = create!(Role {
        code: &code,
        name,
        protected: false
    })
    .await?;

    sync_role_permissions(&role, permissions).await?;

    Ok(role)
}

pub async fn update_role(mut role: Role, code: Option<&str>, name: Option<&str>) -> laravel::Result<Role> {
    if role.is_protected()
        && let Some(code) = code
        && code.trim().to_uppercase() != role.code
    {
        return Err(AuthError::ProtectedRole.into());
    }

    if let Some(code) = code {
        let code = code.trim().to_uppercase();
        if code == RoleCode::SuperAdmin.code() && !is_super_admin(&role) {
            return Err(AuthError::ProtectedRole.into());
        }
        if code != role.code {
            if role.is_protected() {
                return Err(AuthError::ProtectedRole.into());
            }
            update!(role { code: &code }).await?;
        }
    }

    if let Some(name) = name {
        update!(role { name }).await?;
    }

    forget_permission_cache_for_role(&role).await?;

    Ok(role)
}

pub async fn delete_role(role: Role) -> laravel::Result<()> {
    if role.is_protected() {
        return Err(AuthError::ProtectedRole.into());
    }

    forget_permission_cache_for_role(&role).await?;
    role.delete().await?;

    Ok(())
}

pub async fn sync_role_permissions(role: &Role, permissions: &[String]) -> laravel::Result<()> {
    ensure_known_permissions(permissions)?;

    RolePermission::query()
        .filter(RolePermission::role_id.eq(role.id))
        .delete()
        .await?;

    for permission in permissions {
        create!(RolePermission {
            role_id: role.id,
            permission,
        })
        .await?;
    }

    forget_permission_cache_for_role(role).await?;

    Ok(())
}

pub async fn attach_role_permission(role: &Role, permission: &str) -> laravel::Result<()> {
    ensure_known_permissions(&[permission.to_owned()])?;

    let exists = RolePermission::query()
        .filter(RolePermission::role_id.eq(role.id))
        .filter(RolePermission::permission.eq(permission))
        .exists()
        .await?;

    if !exists {
        create!(RolePermission {
            role_id: role.id,
            permission,
        })
        .await?;
        forget_permission_cache_for_role(role).await?;
    }

    Ok(())
}

pub async fn detach_role_permission(role: &Role, permission: &str) -> laravel::Result<()> {
    RolePermission::query()
        .filter(RolePermission::role_id.eq(role.id))
        .filter(RolePermission::permission.eq(permission))
        .delete()
        .await?;

    forget_permission_cache_for_role(role).await?;

    Ok(())
}

fn ensure_known_permissions(permissions: &[String]) -> laravel::Result<()> {
    let known = Permission::all();

    for permission in permissions {
        if !known.iter().any(|name| name == permission) {
            return Err(std::io::Error::other(format!("Unknown permission: {permission}")).into());
        }
    }

    Ok(())
}

/// Delete an admin user. The last active super admin cannot be removed. Their sessions are revoked.
pub async fn delete_user(user: User) -> laravel::Result<()> {
    if user.is_admin && user.active {
        ensure_not_last_super_admin(&user).await?;
    }

    forget_permission_cache(user.id).await?;
    revoke_all_sessions(&user).await?;
    user.delete().await?;

    Ok(())
}

/// Delete the users that exist, after refusing a set that would remove every active super admin.
pub async fn bulk_delete_users(ids: &[i64]) -> laravel::Result<BulkDeleteResult> {
    let found = User::find_many(ids.to_vec()).await?;

    let mut removing_super = 0u64;
    for user in &found {
        if user.is_admin && user.active && user_is_super_admin(user).await? {
            removing_super += 1;
        }
    }
    if removing_super > 0 && active_super_admin_count().await? <= removing_super {
        return Err(AuthError::LastSuperAdmin.into());
    }

    let deleted: Vec<i64> = found.iter().map(|user| user.id).collect();
    for user in found {
        forget_permission_cache(user.id).await?;
        revoke_all_sessions(&user).await?;
        user.delete().await?;
    }

    Ok(BulkDeleteResult::new(ids, deleted))
}

/// Delete the roles that exist, after refusing if any of them is protected (including SUPER_ADMIN).
pub async fn bulk_delete_roles(ids: &[i64]) -> laravel::Result<BulkDeleteResult> {
    let found = Role::find_many(ids.to_vec()).await?;

    if found.iter().any(Role::is_protected) {
        return Err(AuthError::ProtectedRole.into());
    }

    let deleted: Vec<i64> = found.iter().map(|role| role.id).collect();
    for role in found {
        forget_permission_cache_for_role(&role).await?;
        role.delete().await?;
    }

    Ok(BulkDeleteResult::new(ids, deleted))
}
