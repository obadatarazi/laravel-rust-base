//! Refresh tokens, logout everywhere, change password, password reset, 2FA, and role/user APIs.
//!
//! The password below is the user factory's test password, or a test-only 12+ character value.
//! Neither is a real account password.

use app::actions::admin_auth;
use app::models::Role;
use laravel::mail;
use laravel::testing::prelude::*;
use totp_rs::{Builder, Secret};

const PASSWORD: &str = "password";
const NEW_PASSWORD: &str = "new-password-12";

fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}

fn closed_app() -> Application {
    app::testing::configure()
        .with_env("ADMIN_API_ENABLED", "false")
        .create()
}

async fn login(app: &Application, email: &str) -> serde_json::Value {
    app.post("/api/admin/auth/login")
        .json(json!({ "email": email, "password": PASSWORD }))
        .await
        .assert_ok()
        .json()["data"]
        .clone()
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

#[laravel::test(app = closed_app)]
async fn the_kill_switch_closes_new_auth_routes_too(app: Application) -> laravel::Result<()> {
    for path in [
        "/api/admin/auth/login",
        "/api/admin/auth/refresh",
        "/api/admin/auth/password/forgot",
        "/api/admin/auth/password/reset",
        "/api/admin/auth/two-factor/challenge",
        "/api/admin/roles",
        "/api/admin/users",
    ] {
        app.post(path).json(json!({})).await.assert_forbidden();
    }

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn login_issues_access_and_refresh_tokens(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let data = login(&app, &admin.email).await;

    assert_eq!(data["tokenType"], "Bearer");
    assert_eq!(data["twoFactorRequired"], false);
    assert!(data["token"].as_str().unwrap().len() == 64);
    assert!(data["refreshToken"].as_str().unwrap().len() == 64);
    assert!(data["expiresAt"].is_string());
    assert!(data["refreshExpiresAt"].is_string());
    assert!(data["challengeToken"].is_null());

    let token = data["token"].as_str().unwrap();
    let refresh = data["refreshToken"].as_str().unwrap();

    app.assert_database_missing("personal_access_tokens", json!({ "token": token }))
        .await;
    app.assert_database_has(
        "personal_access_tokens",
        json!({ "user_id": admin.id, "token": admin_auth::hash_token(token) }),
    )
    .await;
    app.assert_database_has(
        "refresh_tokens",
        json!({ "user_id": admin.id, "token": admin_auth::hash_token(refresh) }),
    )
    .await;

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn refresh_rotates_and_reuse_revokes_the_family(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let first = login(&app, &admin.email).await;
    let access = first["token"].as_str().unwrap().to_owned();
    let refresh = first["refreshToken"].as_str().unwrap().to_owned();

    let rotated = app
        .post("/api/admin/auth/refresh")
        .json(json!({ "refreshToken": refresh }))
        .await
        .assert_ok()
        .json()["data"]
        .clone();

    let new_access = rotated["token"].as_str().unwrap().to_owned();
    let new_refresh = rotated["refreshToken"].as_str().unwrap().to_owned();
    assert_ne!(new_access, access);
    assert_ne!(new_refresh, refresh);

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&access))
        .await
        .assert_unauthorized();
    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&new_access))
        .await
        .assert_ok();

    app.post("/api/admin/auth/refresh")
        .json(json!({ "refreshToken": refresh }))
        .await
        .assert_unauthorized();

    app.post("/api/admin/auth/refresh")
        .json(json!({ "refreshToken": new_refresh }))
        .await
        .assert_unauthorized();

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&new_access))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn logout_revokes_access_and_its_refresh_token(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let data = login(&app, &admin.email).await;
    let token = data["token"].as_str().unwrap().to_owned();
    let refresh = data["refreshToken"].as_str().unwrap().to_owned();

    app.post("/api/admin/auth/logout")
        .header("authorization", bearer(&token))
        .await
        .assert_ok();

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&token))
        .await
        .assert_unauthorized();

    app.post("/api/admin/auth/refresh")
        .json(json!({ "refreshToken": refresh }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn logout_everywhere_revokes_every_session(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let first = login(&app, &admin.email).await;
    let second = login(&app, &admin.email).await;

    app.post("/api/admin/auth/logout-everywhere")
        .header("authorization", bearer(first["token"].as_str().unwrap()))
        .await
        .assert_ok()
        .assert_json_path("message", "Logged out of every session.");

    for data in [&first, &second] {
        app.get("/api/admin/auth/me")
            .header("authorization", bearer(data["token"].as_str().unwrap()))
            .await
            .assert_unauthorized();
        app.post("/api/admin/auth/refresh")
            .json(json!({ "refreshToken": data["refreshToken"] }))
            .await
            .assert_unauthorized();
    }

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn changing_password_revokes_all_sessions(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let data = login(&app, &admin.email).await;
    let token = data["token"].as_str().unwrap().to_owned();

    app.post("/api/admin/auth/password")
        .header("authorization", bearer(&token))
        .json(json!({
            "currentPassword": "wrong-password",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_unprocessable()
        .assert_json_path("error", "The current password is incorrect.");

    app.post("/api/admin/auth/password")
        .header("authorization", bearer(&token))
        .json(json!({
            "currentPassword": PASSWORD,
            "password": "short",
            "password_confirmation": "short",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    app.post("/api/admin/auth/password")
        .header("authorization", bearer(&token))
        .json(json!({
            "currentPassword": PASSWORD,
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_ok();

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&token))
        .await
        .assert_unauthorized();

    app.post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": PASSWORD }))
        .await
        .assert_unauthorized();

    let again = app
        .post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": NEW_PASSWORD }))
        .await
        .assert_ok()
        .json();
    assert!(again["data"]["token"].as_str().unwrap().len() == 64);

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn password_reset_is_uniform_and_revokes_tokens(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let admin = app::testing::super_admin().await?;
    let session = login(&app, &admin.email).await;

    let unknown = app
        .post("/api/admin/auth/password/forgot")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_ok()
        .json();
    let known = app
        .post("/api/admin/auth/password/forgot")
        .json(json!({ "email": admin.email }))
        .await
        .assert_ok()
        .json();
    assert_eq!(unknown, known);
    assert_eq!(known["data"]["sent"], true);
    assert!(known["data"].get("token").is_none());

    mail.assert_queued_times::<app::mail::AdminPasswordReset>(1);
    let reset_url = mail.queued::<app::mail::AdminPasswordReset>()[0]
        .mailable()
        .reset_url
        .clone();
    let token = reset_url.rsplit('/').next().expect("token in url").to_owned();
    assert!(!token.is_empty());

    app.post("/api/admin/auth/password/reset")
        .json(json!({
            "email": admin.email,
            "token": token,
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_ok();

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(session["token"].as_str().unwrap()))
        .await
        .assert_unauthorized();

    app.post("/api/admin/auth/password/reset")
        .json(json!({
            "email": admin.email,
            "token": token,
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
        }))
        .await
        .assert_unprocessable();

    app.post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": NEW_PASSWORD }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn two_factor_setup_and_login_challenge(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let data = login(&app, &admin.email).await;
    let token = data["token"].as_str().unwrap().to_owned();

    let setup = app
        .post("/api/admin/auth/two-factor/setup")
        .header("authorization", bearer(&token))
        .await
        .assert_ok()
        .json()["data"]
        .clone();

    let secret = setup["secret"].as_str().unwrap();
    let otpauth = setup["otpauthUrl"].as_str().unwrap();
    assert!(otpauth.starts_with("otpauth://totp/"));
    let recovery = setup["recoveryCodes"].as_array().unwrap();
    assert_eq!(recovery.len(), 8);

    let totp = Builder::new()
        .with_secret(Secret::try_from_base32(secret).unwrap())
        .with_account_name(admin.email.clone())
        .with_issuer(Some(laravel::config().app.name.clone()))
        .with_skew(1)
        .build()
        .unwrap();
    let code = totp.generate_current().to_string();

    app.post("/api/admin/auth/two-factor/confirm")
        .header("authorization", bearer(&token))
        .json(json!({ "code": code }))
        .await
        .assert_ok()
        .assert_json_path("data.twoFactorEnabled", true);

    let challenged = app
        .post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": PASSWORD }))
        .await
        .assert_ok()
        .json()["data"]
        .clone();
    assert_eq!(challenged["twoFactorRequired"], true);
    assert!(challenged["token"].is_null());
    assert!(challenged["refreshToken"].is_null());
    let challenge = challenged["challengeToken"].as_str().unwrap().to_owned();

    app.post("/api/admin/auth/two-factor/challenge")
        .json(json!({ "challengeToken": challenge, "code": "000000" }))
        .await
        .assert_unauthorized();

    let code = totp.generate_current().to_string();

    let session = app
        .post("/api/admin/auth/two-factor/challenge")
        .json(json!({ "challengeToken": challenge, "code": code }))
        .await
        .assert_ok()
        .json()["data"]
        .clone();
    assert_eq!(session["twoFactorRequired"], false);
    let access = session["token"].as_str().unwrap().to_owned();

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&access))
        .await
        .assert_ok()
        .assert_json_path("data.twoFactorEnabled", true);

    // Recovery code login, then disable with password + leftover recovery code.
    let challenged = login(&app, &admin.email).await;
    assert_eq!(challenged["twoFactorRequired"], true);
    let challenge = challenged["challengeToken"].as_str().unwrap().to_owned();
    let recovery_code = recovery[0].as_str().unwrap();

    let recovered = app
        .post("/api/admin/auth/two-factor/challenge")
        .json(json!({ "challengeToken": challenge, "recoveryCode": recovery_code }))
        .await
        .assert_ok()
        .json()["data"]
        .clone();
    let access = recovered["token"].as_str().unwrap().to_owned();

    app.post("/api/admin/auth/two-factor/disable")
        .header("authorization", bearer(&access))
        .json(json!({ "password": PASSWORD, "recoveryCode": recovery[1] }))
        .await
        .assert_ok()
        .assert_json_path("data.twoFactorEnabled", false);

    let after = login(&app, &admin.email).await;
    assert_eq!(after["twoFactorRequired"], false);
    assert!(after["token"].as_str().is_some());

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn roles_and_users_are_managed_and_super_admin_is_protected(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let token = login(&app, &admin.email).await["token"].as_str().unwrap().to_owned();
    let auth = bearer(&token);

    let created = app
        .post("/api/admin/roles")
        .header("authorization", auth.as_str())
        .json(json!({
            "code": "editor",
            "name": "Editor",
            "permissions": ["PERMISSION_SHOW_EXAMPLE"],
        }))
        .await
        .assert_created()
        .json();
    let role_id = created["data"]["id"].clone();
    assert_eq!(created["data"]["code"], "EDITOR");
    assert_eq!(created["data"]["protected"], false);

    let super_role = Role::first_where(Role::code.eq("SUPER_ADMIN")).await?.unwrap();
    app.delete(format!("/api/admin/roles/{}", super_role.id))
        .header("authorization", auth.as_str())
        .await
        .assert_unprocessable()
        .assert_json_path("error", "This role is protected and cannot be changed that way.");

    app.put(format!("/api/admin/roles/{}/permissions", role_id))
        .header("authorization", auth.as_str())
        .json(json!({ "permissions": ["PERMISSION_SHOW_EXAMPLE", "PERMISSION_UPDATE_EXAMPLE"] }))
        .await
        .assert_ok()
        .assert_json_path("data.permissions.1", "PERMISSION_UPDATE_EXAMPLE");

    let user = app
        .post("/api/admin/users")
        .header("authorization", auth.as_str())
        .json(json!({
            "name": "Other Admin",
            "email": "other-admin@example.com",
            "password": NEW_PASSWORD,
            "password_confirmation": NEW_PASSWORD,
            "roleIds": [role_id],
        }))
        .await
        .assert_created()
        .json();
    assert_eq!(user["data"]["email"], "other-admin@example.com");
    assert_eq!(user["data"]["roles"], json!(["EDITOR"]));
    assert!(user["data"].get("password").is_none());

    app.delete(format!("/api/admin/users/{}/roles/{}", admin.id, super_role.id))
        .header("authorization", auth.as_str())
        .await
        .assert_unprocessable()
        .assert_json_path("error", "The last super admin cannot be removed.");

    app.get("/api/admin/options/roles")
        .header("authorization", auth.as_str())
        .await
        .assert_ok()
        .assert_json_path("data.resource", "roles");

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn role_endpoints_require_permission(app: Application) -> laravel::Result<()> {
    let reader = app::testing::admin_with(&["PERMISSION_SHOW_EXAMPLE"]).await?;
    let token = login(&app, &reader.email).await["token"].as_str().unwrap().to_owned();

    app.get("/api/admin/roles")
        .header("authorization", bearer(&token))
        .await
        .assert_forbidden();

    Ok(())
}
