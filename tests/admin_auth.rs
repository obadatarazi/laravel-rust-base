//! Admin authentication and permissions: bearer tokens from `POST /api/admin/auth/login`,
//! `Authenticate::via::<AdminTokens>()` (401), active admin (403), per-action permissions (403).
//!
//! The password below is the user factory's test password, not a real one.

use app::actions::admin_auth;
use app::models::{Example, PersonalAccessToken, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const PASSWORD: &str = "password";

fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}

async fn log_in(app: &Application, email: &str) -> String {
    app.post("/api/admin/auth/login")
        .json(json!({ "email": email, "password": PASSWORD }))
        .await
        .assert_ok()
        .json()["data"]["token"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

#[laravel::test(app = admin_app)]
async fn an_admin_logs_in_and_uses_the_token(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;

    let response = app
        .post("/api/admin/auth/login")
        .json(json!({ "email": admin.email.to_uppercase(), "password": PASSWORD }))
        .await;

    response
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "data": {
                "tokenType": "Bearer",
                "user": { "id": admin.id, "email": admin.email, "roles": ["SUPER_ADMIN"] },
            },
        }))
        .assert_json_missing_path("data.user.password");

    let token = response.json()["data"]["token"].as_str().unwrap().to_owned();
    assert_eq!(token.len(), 64);

    // Only the hash is stored.
    app.assert_database_missing("personal_access_tokens", json!({ "token": token }))
        .await;
    app.assert_database_has(
        "personal_access_tokens",
        json!({ "user_id": admin.id, "token": admin_auth::hash_token(&token) }),
    )
    .await;

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&token))
        .await
        .assert_ok()
        .assert_json_path("data.email", admin.email.as_str())
        .assert_json_path("data.permissions.0", "MANAGE_EXAMPLE");

    app.get("/api/admin/examples")
        .header("authorization", bearer(&token))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn wrong_credentials_get_401_without_saying_which_part_is_wrong(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let expected = json!({ "success": false, "error": "These credentials do not match our records." });

    app.post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": "not the password" }))
        .await
        .assert_unauthorized()
        .assert_exact_json(expected.clone());

    app.post("/api/admin/auth/login")
        .json(json!({ "email": "nobody@example.com", "password": PASSWORD }))
        .await
        .assert_unauthorized()
        .assert_exact_json(expected);

    app.post("/api/admin/auth/login")
        .json(json!({ "email": "not-an-email" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email", "password"]);

    assert_eq!(PersonalAccessToken::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn only_active_admins_may_log_in(app: Application) -> laravel::Result<()> {
    let customer = User::factory().create().await?;

    app.post("/api/admin/auth/login")
        .json(json!({ "email": customer.email, "password": PASSWORD }))
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "success": false, "error": "Only admin users may use the admin API." }));

    let mut inactive = app::testing::super_admin().await?;
    update!(inactive { active: false }).await?;

    app.post("/api/admin/auth/login")
        .json(json!({ "email": inactive.email, "password": PASSWORD }))
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "success": false, "error": "This admin account is inactive." }));

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn admin_routes_need_a_valid_token(app: Application) -> laravel::Result<()> {
    let unauthenticated = json!({ "success": false, "error": "Unauthenticated." });

    app.get("/api/admin/examples")
        .await
        .assert_unauthorized()
        .assert_exact_json(unauthenticated.clone());

    app.get("/api/admin/examples")
        .header("authorization", "Bearer not-a-real-token")
        .await
        .assert_unauthorized()
        .assert_exact_json(unauthenticated.clone());

    // An expired token.
    let admin = app::testing::super_admin().await?;
    let token = log_in(&app, &admin.email).await;
    app.travel(2.days());

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&token))
        .await
        .assert_unauthorized()
        .assert_exact_json(unauthenticated);

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn logout_revokes_the_token(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    let token = log_in(&app, &admin.email).await;
    let other = log_in(&app, &admin.email).await;

    app.post("/api/admin/auth/logout")
        .header("authorization", bearer(&token))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Logged out.", "data": { "revoked": true } }));

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&token))
        .await
        .assert_unauthorized();

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&other))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn a_token_of_a_user_who_lost_admin_rights_gets_403(app: Application) -> laravel::Result<()> {
    let mut admin = app::testing::super_admin().await?;
    let token = log_in(&app, &admin.email).await;

    update!(admin { is_admin: false }).await?;

    app.get("/api/admin/auth/me")
        .header("authorization", bearer(&token))
        .await
        .assert_forbidden()
        .assert_json_path("error", "Only admin users may use the admin API.");

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn permissions_are_enforced_per_action(app: Application) -> laravel::Result<()> {
    let example = Example::factory().create().await?;
    let forbidden = json!({ "success": false, "error": "You do not have permission to do this." });

    // No role at all: may sign in and see themselves, nothing else.
    let nobody = app::testing::admin_with(&[]).await?;
    app.get("/api/admin/auth/me").acting_as(&nobody).await.assert_ok();
    app.get("/api/admin/examples")
        .acting_as(&nobody)
        .await
        .assert_forbidden()
        .assert_exact_json(forbidden.clone());

    // Show only: reads, but no writes.
    let reader = app::testing::admin_with(&["PERMISSION_SHOW_EXAMPLE"]).await?;
    app.get("/api/admin/examples").acting_as(&reader).await.assert_ok();
    app.get(format!("/api/admin/examples/{}", example.id))
        .acting_as(&reader)
        .await
        .assert_ok();
    app.get("/api/admin/examples/export")
        .acting_as(&reader)
        .await
        .assert_ok();
    app.post("/api/admin/examples")
        .acting_as(&reader)
        .json(json!({ "title": "Nope" }))
        .await
        .assert_forbidden()
        .assert_exact_json(forbidden.clone());
    app.delete(format!("/api/admin/examples/{}", example.id))
        .acting_as(&reader)
        .await
        .assert_forbidden();

    // Delete also lets you read (AromaCare's appendGeneralPermissions), but not create.
    let deleter = app::testing::admin_with(&["PERMISSION_DELETE_EXAMPLE"]).await?;
    app.get("/api/admin/examples").acting_as(&deleter).await.assert_ok();
    app.post("/api/admin/examples")
        .acting_as(&deleter)
        .json(json!({ "title": "Nope" }))
        .await
        .assert_forbidden();
    app.post("/api/admin/examples/bulk-delete")
        .acting_as(&deleter)
        .json(json!({ "ids": [example.id] }))
        .await
        .assert_ok();

    // MANAGE covers everything in the section.
    let manager = app::testing::admin_with(&["MANAGE_EXAMPLE"]).await?;
    app.post("/api/admin/examples")
        .acting_as(&manager)
        .json(json!({ "title": "Managed" }))
        .await
        .assert_created();

    // A role for another section's permission doesn't help.
    let stranger = app::testing::admin_with(&["MANAGE_SOMETHING_ELSE"]).await?;
    app.get("/api/admin/examples")
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn auth_errors_follow_x_locale(app: Application) -> laravel::Result<()> {
    app.get("/api/admin/examples")
        .header("x-locale", "ar")
        .await
        .assert_unauthorized()
        .assert_header("content-language", "ar")
        .assert_exact_json(json!({ "success": false, "error": "غير مسجل الدخول." }));

    let nobody = app::testing::admin_with(&[]).await?;
    app.get("/api/admin/examples")
        .acting_as(&nobody)
        .header("x-locale", "ar")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "success": false, "error": "ليس لديك صلاحية للقيام بهذا الإجراء." }));

    app.post("/api/admin/auth/login")
        .header("x-locale", "ar")
        .json(json!({ "email": nobody.email, "password": "wrong" }))
        .await
        .assert_unauthorized()
        .assert_exact_json(json!({ "success": false, "error": "بيانات الدخول هذه غير مطابقة لسجلاتنا." }));

    Ok(())
}

#[laravel::test(app = admin_app)]
async fn failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;

    for _ in 0..5 {
        app.post("/api/admin/auth/login")
            .json(json!({ "email": admin.email, "password": "wrong" }))
            .await
            .assert_unauthorized();
    }

    // Even the right password waits once the limit is hit.
    app.post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": PASSWORD }))
        .await
        .assert_status(429)
        .assert_header_present("retry-after");

    app.travel(2.minutes());

    log_in(&app, &admin.email).await;

    Ok(())
}

#[laravel::test]
async fn the_switch_still_closes_everything_when_off(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;

    app.post("/api/admin/auth/login")
        .json(json!({ "email": admin.email, "password": PASSWORD }))
        .await
        .assert_forbidden();

    app.get("/api/admin/examples")
        .acting_as(&admin)
        .await
        .assert_forbidden();

    // The website API stays public.
    app.get("/api/examples").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn admin_create_makes_a_super_admin_without_a_password_in_the_repo(app: Application) -> laravel::Result<()> {
    app.command_args(["admin:create", "--email", "Owner@Example.com", "--name", "Owner"])
        .expects_password("Password (at least 12 characters)", "a-long-local-secret")
        .expects_password("Repeat the password", "a-long-local-secret")
        .await
        .assert_successful();

    let user = User::first_where(User::email.eq("owner@example.com")).await?.unwrap();
    assert!(user.is_admin && user.active);
    assert!(laravel::hash::check("a-long-local-secret", &user.password).await);
    assert!(
        admin_auth::has_permission(
            &user,
            app::constant::Permission::new(
                app::constant::PermissionSection::Example,
                app::constant::Ability::Delete,
            )
        )
        .await?
    );

    app.command_args(["admin:create", "--email", "short@example.com", "--name", "Short"])
        .expects_password("Password (at least 12 characters)", "a-long-local-secret")
        .expects_password("Repeat the password", "something-else-entirely")
        .await
        .assert_failed();

    assert!(User::first_where(User::email.eq("short@example.com")).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn install_creates_the_first_admin_without_touching_dotenv(app: Application) -> laravel::Result<()> {
    app.command_args([
        "install",
        "--email",
        "Install@Example.com",
        "--name",
        "Installer",
        "--skip-env",
        "--skip-migrate",
    ])
    .expects_password("Password (at least 12 characters)", "a-long-local-secret")
    .expects_password("Repeat the password", "a-long-local-secret")
    .await
    .assert_successful();

    let user = User::first_where(User::email.eq("install@example.com")).await?.unwrap();
    assert!(user.is_admin && user.active);
    assert!(laravel::hash::check("a-long-local-secret", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn expired_tokens_are_pruned(app: Application) -> laravel::Result<()> {
    let admin = app::testing::super_admin().await?;
    admin_auth::issue_token(&admin, 60).await?;
    create!(PersonalAccessToken {
        user_id: admin.id,
        name: "old",
        token: admin_auth::hash_token("old"),
        expires_at: laravel::now().minus(1.minutes()),
    })
    .await?;

    app.command("admin:prune-tokens").await.assert_successful();

    assert_eq!(PersonalAccessToken::query().count().await?, 1);

    Ok(())
}
