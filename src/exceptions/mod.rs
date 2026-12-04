//! API error format, AromaCare's `app/Exceptions/Handler.php` render rules for `api/*`.
//!
//! Registered from `src/app.rs` with `with_errors`, using only the documented `Errors` builder:
//!
//! - validation (`InvalidInput`, 422 or 400): `{ "success": false, "error": first message,
//!   "errors": { field: [messages] } }`;
//! - admin auth errors (`AuthError`, and any 401): `{ "success": false, "error": message }` with
//!   the `auth.*` message (`Unauthenticated.`, `You do not have permission to do this.`, ...);
//! - every other API error: `{ "success": false, "error": reason }`, where reason is the HTTP
//!   reason phrase (`Not Found`, `Forbidden`, ...) and always `Server Error` for 5xx, so SQL and
//!   internals never reach clients.
//!
//! Both follow the request's language (`x-locale`, then `Accept-Language`; see `src/i18n`):
//! `x-locale: ar` gets `العنصر غير موجود` instead of `Not Found`, and translated validation
//! messages. The language is read from the request here, not from the `set_locale` middleware,
//! because a URL that matches no route never runs the `api` middleware group.
//!
//! Web (non-`/api`) errors keep Laravel's pages.

mod auth;

pub use auth::AuthError;

use laravel::errors::Errors;
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::validation::InvalidInput;

use crate::http::api_base::ErrorResponse;
use crate::i18n::{self, Locale};

pub fn register(errors: &mut Errors) {
    errors.render(|error: &InvalidInput, request, status| {
        if !is_api(request) {
            return None;
        }

        let locale = i18n::resolve(request);
        let (summary, fields) = i18n::translate_invalid_input(locale, error);
        let body = ErrorResponse::new(summary).with_errors(fields);

        Some(localized((status, Json(body)).into_response(), locale))
    });

    errors.respond(|response, error, request| {
        if !is_api(request) || error.is::<InvalidInput>() {
            return response;
        }

        let locale = i18n::resolve(request);
        let message = match error.downcast_ref::<AuthError>() {
            Some(auth) => i18n::trans_in(locale, auth.key(), &[]),
            // Every 401 here is "no valid bearer token" (`Authenticate::via`), AromaCare's
            // `exceptions.unauthenticated`.
            None if error.status() == StatusCode::UNAUTHORIZED => i18n::trans_in(locale, "auth.unauthenticated", &[]),
            None => i18n::error_message(locale, error.status()),
        };

        let mut body = (error.status(), Json(ErrorResponse::new(message))).into_response();

        // The new body would drop the 429's `Retry-After` (rate-limiting.md, "Responses"); put
        // it back from the documented `TooManyAttempts::retry_after`.
        if let Some(throttled) = error.downcast_ref::<TooManyAttempts>() {
            let seconds = throttled.retry_after().as_secs().max(1);
            body = body.with_header("retry-after", seconds.to_string());
        }

        localized(body, locale)
    });
}

fn localized(response: Response, locale: Locale) -> Response {
    response.with_header(i18n::RESPONSE_HEADER, locale.code())
}

fn is_api(request: &Request) -> bool {
    let path = request.path();

    path == "/api" || path.starts_with("/api/")
}
