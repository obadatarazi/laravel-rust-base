//! Everything HTTP, AromaCare's `app/Http`.
//!
//! | Module | AromaCare |
//! | --- | --- |
//! | `api_base` | `Controllers/Api/ApiController.php` + `Traits/ApiResponser.php` |
//! | `guards` | `config/auth.php` `api` guard (Passport) → a documented `RequestGuard` |
//! | `docs` | `Http/Docs` (Schemas, Parameters.php) + L5-Swagger: modules, generator |
//! | `handlers` | `Http/Controllers` |
//! | `middleware` | `Http/Middleware` |
//! | `query_filter` | `Http/QueryFilter` |
//! | `requests` | `Http/Requests` |
//! | `resources` | `Http/Resources` |

pub mod api_base;
pub mod docs;
pub mod guards;
pub mod handlers;
pub mod middleware;
pub mod query_filter;
pub mod requests;
pub mod resources;
