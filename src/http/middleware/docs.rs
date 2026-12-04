//! Gate for `/docs` and `/openapi.json`.
//!
//! In `local` and `testing`, the pages are open unless `DOCS_TOKEN` is set (the friend path and
//! the existing docs tests). Outside those environments, docs stay off unless `DOCS_ENABLED=true`
//! **and** `DOCS_TOKEN` is set; then the request must send that token as `x-docs-token` or the
//! `docs_token` cookie from `POST /docs/unlock`. Swagger's Authorize bearer button does not
//! protect these pages — it only attaches a token to Try it out calls.

use laravel::config::Section;
use laravel::config::app::Environment;
use laravel::http::{Next, Request, Response, middleware};

use crate::config::services::Docs;

const COOKIE: &str = "docs_token";
const HEADER: &str = "x-docs-token";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocsDecision {
    Allow,
    /// Docs are disabled in this environment.
    NotFound,
    /// Docs are on, but this request did not present the shared secret.
    Unauthorized,
}

pub fn decision(request: &Request, docs: &Docs) -> DocsDecision {
    let env = &laravel::config().app.env;
    let token = docs.token.as_deref().map(str::trim).filter(|value| !value.is_empty());
    let is_dev = matches!(env, Environment::Local | Environment::Testing) || env.is_local();

    if is_dev {
        return match token {
            None => DocsDecision::Allow,
            Some(expected) if presents_token(request, expected) => DocsDecision::Allow,
            Some(_) => DocsDecision::Unauthorized,
        };
    }

    if docs.enabled != Some(true) || token.is_none() {
        return DocsDecision::NotFound;
    }

    let expected = token.expect("checked");
    if presents_token(request, expected) {
        DocsDecision::Allow
    } else {
        DocsDecision::Unauthorized
    }
}

fn presents_token(request: &Request, expected: &str) -> bool {
    if request
        .header(HEADER)
        .is_some_and(|value| values_match(value, expected))
    {
        return true;
    }

    request
        .cookie(COOKIE)
        .is_some_and(|value| values_match(&value, expected))
}

fn values_match(left: &str, right: &str) -> bool {
    left.trim() == right
}

#[middleware]
pub async fn ensure_docs_allowed(docs: Section<Docs>, request: Request, next: Next) -> laravel::Result<Response> {
    match decision(&request, &docs) {
        DocsDecision::Allow => Ok(next.run(request).await),
        DocsDecision::NotFound => Err(laravel::abort(404)),
        DocsDecision::Unauthorized => Err(laravel::abort(401)),
    }
}

pub fn cookie_name() -> &'static str {
    COOKIE
}

/// Whether this environment would serve docs at all (ignoring the request's token).
pub fn environment_allows(docs: &Docs) -> DocsDecision {
    let env = &laravel::config().app.env;
    let token = docs.token.as_deref().map(str::trim).filter(|value| !value.is_empty());
    let is_dev = matches!(env, Environment::Local | Environment::Testing) || env.is_local();

    if is_dev {
        DocsDecision::Allow
    } else if docs.enabled == Some(true) && token.is_some() {
        DocsDecision::Unauthorized
    } else {
        DocsDecision::NotFound
    }
}
