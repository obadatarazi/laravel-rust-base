//! Request handlers, AromaCare's `app/Http/Controllers`.
//!
//! - `welcome` is the scaffold's web page at `/`.
//! - `openapi` serves `/openapi.json`, built from `src/http/handlers/api/openapi`.
//! - `api/` holds the website API (AromaCare `Controllers/Api/XController`).
//! - `api/admin/` holds the admin API (AromaCare `Controllers/Api/Admin/AdminXController`).
//!
//! Handlers stay thin: take typed input, call an action, wrap the result with `api_base`.

pub mod api;
pub mod docs;
pub mod openapi;
pub mod welcome;
