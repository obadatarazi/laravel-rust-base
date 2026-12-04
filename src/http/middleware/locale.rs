//! AromaCare's `SetLocale`: picks the request's language for everything after it.

use laravel::http::{Next, Request, Response, middleware};

use crate::i18n;

/// Reads `x-locale` (then `Accept-Language`), stores the language for [`i18n::current`], and
/// answers with `Content-Language`. Registered on the `api` group in `src/app.rs`.
///
/// Errors on `/api` read the language from the request themselves (`src/exceptions`), because a
/// URL that matches no route never reaches the `api` group.
#[middleware]
pub async fn set_locale(request: Request, next: Next) -> Response {
    let locale = i18n::resolve(&request);
    i18n::set_current(locale);

    let response = next.run(request).await;

    response.with_header(i18n::RESPONSE_HEADER, locale.code())
}
