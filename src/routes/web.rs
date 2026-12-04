use laravel::prelude::*;

use crate::http::handlers::{docs, openapi, welcome};
use crate::http::middleware::ensure_docs_allowed;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // API docs. Default: open only in `local` / `testing` when `DOCS_TOKEN` is unset (friend
    // path). Outside those environments they stay off unless `DOCS_ENABLED=true` and `DOCS_TOKEN`
    // is set; then the request must present that token (`x-docs-token` or the `docs_token` cookie
    // from `/docs/unlock`). Do not expose `/docs` on a public server. Swagger's Authorize button
    // is for trying APIs, not for protecting this page.
    route.middleware(ensure_docs_allowed).group(|route| {
        route.get("/openapi.json", openapi::show);
        route.view("/docs", "docs");
    });

    route.get("/docs/unlock", docs::unlock_form);
    route.post("/docs/unlock", docs::unlock);

    // Browser form for the password-reset email link. The API is `POST /api/admin/auth/password/reset`.
    route.get("/reset-password/{token}", docs::reset_password_form);

    route.fallback(async || laravel::abort(404));
}
