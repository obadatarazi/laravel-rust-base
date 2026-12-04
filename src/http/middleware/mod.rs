//! HTTP middleware, AromaCare's `app/Http/Middleware`.

mod admin_api;
pub mod docs;
mod handle_inertia_requests;
mod locale;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use admin_api::{ensure_admin_api_enabled, ensure_admin_user, ensure_permission};
pub use docs::{cookie_name as docs_cookie_name, ensure_docs_allowed};
pub use handle_inertia_requests::HandleInertiaRequests;
pub use locale::set_locale;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
