//! Admin API handlers, AromaCare's `app/Http/Controllers/Api/Admin`.
//!
//! Routes live under `/api/admin`: `auth::login` is public (behind the `ADMIN_API_ENABLED`
//! switch); everything else needs a bearer token (`Authenticate::via::<AdminTokens>()`), an
//! active admin (`ensure_admin_user`) and, per action, a permission (`ensure_permission`). See
//! `src/routes/api.rs` and `features/auth/README.md`.
//!
//! Operations that are not one of the seven resource actions get their own module, as the
//! Laravel for Rust skill asks: `*_exports` (AromaCare `export`) and `*_bulk_deletes`
//! (AromaCare `bulkDestroy`).

pub mod auth;
pub mod example_bulk_deletes;
pub mod example_exports;
pub mod examples;
pub mod options;
pub mod permissions;
pub mod role_bulk_deletes;
pub mod role_exports;
pub mod roles;
pub mod user_bulk_deletes;
pub mod user_exports;
pub mod users;
