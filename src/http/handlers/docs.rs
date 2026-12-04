//! Unlock form for `/docs` when `DOCS_TOKEN` is set, and the password-reset browser page.

use laravel::config::Section;
use laravel::cookie::Cookie;
use laravel::prelude::*;

use crate::config::services::Docs;
use crate::http::middleware::{self, docs_cookie_name};

#[laravel::input]
#[validate(anyone)]
pub struct UnlockDocsRequest {
    #[validate(required.message("validation.required"))]
    pub token: String,
}

/// `GET /docs/unlock`: a small form that sets the docs cookie.
pub async fn unlock_form(docs: Section<Docs>) -> laravel::Result<impl IntoResponse> {
    require_unlockable(&docs)?;

    Ok(view("docs-unlock", ()))
}

/// `POST /docs/unlock`.
pub async fn unlock(docs: Section<Docs>, Valid(input): Valid<UnlockDocsRequest>) -> laravel::Result<impl IntoResponse> {
    require_unlockable(&docs)?;

    let expected = docs.token.as_deref().map(str::trim).unwrap_or("");
    if input.token.trim() != expected {
        return Err(laravel::abort(401));
    }

    Ok(Redirect::to("/docs").with_cookie(
        Cookie::new(docs_cookie_name(), input.token.trim())
            .http_only(true)
            .path("/")
            .max_age(1.day()),
    ))
}

/// `GET /reset-password/{token}`: a form that posts to the password-reset API.
pub async fn reset_password_form(token: String) -> impl IntoResponse {
    view("reset-password", data! { token => token })
}

fn require_unlockable(docs: &Docs) -> laravel::Result<()> {
    let configured = docs.token.as_deref().map(str::trim).filter(|value| !value.is_empty());
    if configured.is_none() {
        return Err(laravel::abort(404));
    }

    if middleware::docs::environment_allows(docs) == middleware::docs::DocsDecision::NotFound {
        return Err(laravel::abort(404));
    }

    Ok(())
}
