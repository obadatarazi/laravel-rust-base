//! API docs, declared next to the API they describe (AromaCare: `#[OA\...]` on each controller).
//!
//! Each file declares one API module with the private `api_openapi` builder: usually a single
//! `Resource` whose website/admin sides expand into every route's operations, plus custom
//! operations for routes outside `resource!`.
//!
//! **Adding a resource's docs:** copy `examples.rs`, adjust, add `mod <things>;` and one line to
//! [`modules`]. Then `laravel openapi:generate`. `cargo test` fails if you forget.

use api_openapi::Module;

mod admin_auth;
mod examples;
mod options;
mod permissions;
mod roles;
mod system;
mod users;

/// Every documented API module, in Swagger UI order.
pub fn modules() -> Vec<Module> {
    vec![
        system::module(),
        options::module(),
        admin_auth::module(),
        permissions::module(),
        roles::module(),
        users::module(),
        examples::module(),
    ]
}
