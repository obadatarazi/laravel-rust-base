//! The app side of the API docs, AromaCare's `app/Http/Docs` + L5-Swagger config.
//!
//! The generator is the private crate `crates/api_openapi` (no framework dependency). This module
//! gives it what only the app knows:
//!
//! | Piece | AromaCare | Here |
//! | --- | --- | --- |
//! | Shared parameters | `Docs/Parameters.php` | [`parameters`] |
//! | Resource schemas, request bodies | `Docs/Schemas/*Schema.php`, FormRequests | [`schemas`] |
//! | Error shapes | `Exceptions\Handler::render` | [`errors`] (mirrors `src/exceptions`) |
//! | Envelopes, title, admin note, module list | `config/l5-swagger.php` | [`openapi`] |
//! | Endpoint docs (`#[OA\...]` on controllers) | controllers | `src/http/handlers/api/openapi/` (one resource declaration per API module) |
//!
//! `tests/docs.rs` fails when a route has no docs, methods differ from `laravel route:list`, a
//! schema drifts from the real JSON, an error body differs from the renderer, or
//! `docs/openapi.json` is stale.

pub mod errors;
pub mod openapi;
pub mod parameters;
pub mod schemas;

pub use api_openapi as builder;

use api_openapi::PermissionDoc;

use crate::constant::Permission;

/// The app's permission as the docs show it. Enforced by `ensure_permission`
/// (`src/http/middleware/admin_api.rs`), so `enforced` is `true`.
pub fn permission(permission: Permission) -> PermissionDoc {
    PermissionDoc {
        name: permission.name(),
        satisfied_by: permission.satisfied_by(),
        enforced: true,
    }
}
