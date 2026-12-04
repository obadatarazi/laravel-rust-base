//! API routes. Laravel prefixes every URI here with `/api`.
//!
//! AromaCare's `routes/api.php` splits the website API (`/api/...`, public) from the admin API
//! (`Route::prefix('/admin/auth')` for login, `Route::prefix('/admin')->middleware('auth:api')`
//! for the rest, plus spatie `permission:` middleware per action). The same split is kept below.

use laravel::prelude::*;

use crate::http::handlers::api::{locales, options, ping, version};
use crate::http::middleware::ensure_admin_api_enabled;

pub fn routes(route: &mut Router) {
    route.get("/version", version::show);
    route.get("/ping", ping::show);
    route.get("/locales", locales::index);

    // AromaCare: public `GET /api/options/...` (OptionController). Filter types live here.
    route.get("/options", options::index);
    route.get("/options/examples", options::examples);

    website(route);

    // `ADMIN_API_ENABLED` is only a kill switch; the bearer token, admin check and permissions
    // inside `admin::routes` are the protection. See `features/auth/README.md`.
    route
        .prefix("/admin")
        .middleware(ensure_admin_api_enabled)
        .group(admin::routes);
}

fn website(route: &mut Router) {
    use laravel::routing::resource;

    use crate::http::handlers::api::examples;

    route.get("/examples/slug/{example:slug}", examples::show);
    resource!(examples::{index, show});
}

mod admin {
    use laravel::auth::Authenticate;
    use laravel::http::middleware::{LimitUploads, Throttle};
    use laravel::prelude::*;
    use laravel::routing::{Action, resource};

    use crate::constant::{Ability, Permission, PermissionSection};
    use crate::http::guards::AdminTokens;
    use crate::http::handlers::api::admin::{
        auth, example_bulk_deletes, example_exports, examples, options, permissions, role_bulk_deletes, role_exports,
        roles, user_bulk_deletes, user_exports, users,
    };
    use crate::http::middleware::{ensure_admin_user, ensure_permission};

    pub fn routes(route: &mut Router) {
        // Public: AromaCare's `POST /api/admin/auth/login`. Failed attempts are also limited per
        // email + IP inside the handler; this caps everything else per client.
        route
            .post("/auth/login", auth::login)
            .middleware(Throttle::per_minute(30).bucket("admin-login"));
        route
            .post("/auth/refresh", auth::refresh)
            .middleware(Throttle::per_minute(30).bucket("admin-refresh"));
        route
            .post("/auth/password/forgot", auth::forgot_password)
            .middleware(Throttle::per_minute(10).bucket("admin-password-forgot"));
        route
            .post("/auth/password/reset", auth::reset_password)
            .middleware(Throttle::per_minute(10).bucket("admin-password-reset"));
        route
            .post("/auth/two-factor/challenge", auth::two_factor_challenge)
            .middleware(Throttle::per_minute(30).bucket("admin-two-factor-challenge"));

        // Everything else: bearer token (401), active admin (403), then a permission (403).
        route
            .middleware((Authenticate::via::<AdminTokens>(), ensure_admin_user))
            .group(signed_in);
    }

    fn signed_in(route: &mut Router) {
        route.get("/auth/me", auth::me);
        route.post("/auth/logout", auth::logout);
        route.post("/auth/logout-everywhere", auth::logout_everywhere);
        route.post("/auth/password", auth::change_password);
        route.post("/auth/two-factor/setup", auth::two_factor_setup);
        route.post("/auth/two-factor/confirm", auth::two_factor_confirm);
        route.post("/auth/two-factor/disable", auth::two_factor_disable);
        route.post("/auth/two-factor/recovery-codes", auth::two_factor_recovery_codes);

        let can_role = |ability| ensure_permission(Permission::new(PermissionSection::Role, ability));
        let can_user = |ability| ensure_permission(Permission::new(PermissionSection::User, ability));
        route
            .get("/options/roles", options::roles)
            .middleware(can_role(Ability::Show));
        route
            .get("/options/users", options::users)
            .middleware(can_user(Ability::Show));
        route
            .get("/options/permissions", options::permissions)
            .middleware(ensure_permission(Permission::LIST));

        route
            .get("/roles/export", role_exports::show)
            .middleware(can_role(Ability::Show));
        route
            .post("/roles/bulk-delete", role_bulk_deletes::store)
            .middleware(can_role(Ability::Delete));
        resource!(roles)
            .middleware_for([Action::Index, Action::Show], can_role(Ability::Show))
            .middleware_for([Action::Store], can_role(Ability::Create))
            .middleware_for([Action::Update], can_role(Ability::Update))
            .middleware_for([Action::Destroy], can_role(Ability::Delete));
        route
            .put("/roles/{role}/permissions", roles::sync_permissions)
            .middleware(can_role(Ability::Update));
        route
            .post("/roles/{role}/permissions", roles::attach_permission)
            .middleware(can_role(Ability::Update));
        route
            .delete("/roles/{role}/permissions/{permission}", roles::detach_permission)
            .middleware(can_role(Ability::Update));

        route
            .get("/users/export", user_exports::show)
            .middleware(can_user(Ability::Show));
        route
            .post("/users/bulk-delete", user_bulk_deletes::store)
            .middleware(can_user(Ability::Delete));
        resource!(users)
            .middleware_for([Action::Index, Action::Show], can_user(Ability::Show))
            .middleware_for([Action::Store], can_user(Ability::Create))
            .middleware_for([Action::Update], can_user(Ability::Update))
            .middleware_for([Action::Destroy], can_user(Ability::Delete));
        route
            .post("/users/{user}/roles", users::assign_roles)
            .middleware(can_user(Ability::Update));
        route
            .delete("/users/{user}/roles/{role}", users::remove_role)
            .middleware(can_user(Ability::Update));

        // Catalog only: AromaCare `GET /permissions` + `GET /role/by-section`. No permission CRUD.
        route
            .get("/permissions/by-section", permissions::by_section)
            .middleware(ensure_permission(Permission::LIST));
        route
            .get("/permissions", permissions::index)
            .middleware(ensure_permission(Permission::LIST));

        let can = |ability| ensure_permission(Permission::new(PermissionSection::Example, ability));

        route
            .get("/options/examples", options::examples)
            .middleware(can(Ability::Show));
        route
            .get("/examples/export", example_exports::show)
            .middleware(can(Ability::Show));
        route
            .post("/examples/bulk-delete", example_bulk_deletes::store)
            .middleware(can(Ability::Delete));

        resource!(examples)
            .middleware_for([Action::Index, Action::Show], can(Ability::Show))
            .middleware_for([Action::Store], (can(Ability::Create), LimitUploads::megabytes(16)))
            .middleware_for([Action::Update], (can(Ability::Update), LimitUploads::megabytes(16)))
            .middleware_for([Action::Destroy], can(Ability::Delete));
    }
}
