use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            // Admin tests open the switch per test (`admin_app` in tests/examples.rs), whatever `.env`
            // says, and sign in with `.acting_as(&super_admin().await?)`.
            ("ADMIN_API_ENABLED", "false"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// An active admin with the `SUPER_ADMIN` role, for `.acting_as(&admin)` in admin API tests.
pub async fn super_admin() -> laravel::Result<crate::models::User> {
    let user = crate::models::User::factory().admin().create().await?;

    crate::actions::admin_auth::make_super_admin(user).await
}

/// An active admin whose only role grants exactly `permissions` (such as
/// `["PERMISSION_SHOW_EXAMPLE"]`). An empty list gives no role at all.
pub async fn admin_with(permissions: &[&str]) -> laravel::Result<crate::models::User> {
    use laravel::model::create;

    use crate::models::{Role, RolePermission, User};

    let user = User::factory().admin().create().await?;

    if permissions.is_empty() {
        return Ok(user);
    }

    let role = create!(Role {
        code: format!("TEST_{}", user.id),
        name: "Test role",
    })
    .await?;

    for permission in permissions {
        create!(RolePermission {
            role_id: role.id,
            permission: *permission
        })
        .await?;
    }

    user.roles().attach(&role).await?;

    Ok(user)
}
