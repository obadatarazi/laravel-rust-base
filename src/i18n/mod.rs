//! Multi-language support, AromaCare's `SetLocale` middleware + `lang/*` + translated models.
//!
//! Laravel for Rust 0.1.x has no translator, so this module is the app's own small one, built
//! only on documented pieces:
//!
//! - the language is read from the request with `request.header(..)` (requests guide);
//! - [`set_locale`](crate::http::middleware::set_locale) stores it in the request's context
//!   with `laravel::context::add` (context guide), so any code in the request can call
//!   [`current`];
//! - strings live in `lang/<code>.json`, compiled into the binary with `include_str!`.
//!
//! **Which language wins**, first match:
//!
//! 1. the `x-locale` header (AromaCare's header), such as `x-locale: ar`;
//! 2. the `Accept-Language` header, highest `q` first, such as `ar-SY,ar;q=0.9,en;q=0.8`;
//! 3. [`Locale::DEFAULT`] (`en`).
//!
//! Unsupported values are ignored, like AromaCare's `SetLocale`. A region (`ar-SY`, `en_US`) is
//! read as its language. A string missing from a language falls back to [`Locale::FALLBACK`],
//! then to the key itself.
//!
//! **Adding a language:** add a variant to [`Locale`] (and to `ALL`, `code`, `source`), add
//! `lang/<code>.json` with every key of `lang/en.json`, then `laravel openapi:generate`.
//! `cargo test` fails while a key is missing.

mod catalog;
mod validation;

use laravel::http::Request;
use serde::Serialize;

pub use catalog::{attribute, keys, lookup, trans, trans_in, trans_with};
pub use validation::{translate_invalid_input, translate_message, translation_locales};

/// The `x-locale` request header (lowercase, as HTTP/2 sends it; matching is case-insensitive).
pub const HEADER: &str = "x-locale";

/// The response header that tells the client which language it got.
pub const RESPONSE_HEADER: &str = "content-language";

const CONTEXT_KEY: &str = "locale";

/// A language the app speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    En,
    Ar,
}

impl Locale {
    /// Every supported language, default first.
    pub const ALL: [Locale; 2] = [Locale::En, Locale::Ar];

    /// The language of requests that ask for none (or only unsupported ones), and of the base
    /// columns of translated models (`examples.title` is English).
    pub const DEFAULT: Locale = Locale::En;

    /// Where a missing string or translation is looked up next.
    pub const FALLBACK: Locale = Locale::En;

    /// The codes of [`Locale::ALL`], for OpenAPI enums.
    pub const CODES: &'static [&'static str] = &["en", "ar"];

    pub const fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Ar => "ar",
        }
    }

    /// The `lang/<code>.json` file, compiled in.
    const fn source(self) -> &'static str {
        match self {
            Locale::En => include_str!("../../lang/en.json"),
            Locale::Ar => include_str!("../../lang/ar.json"),
        }
    }

    /// `ar`, `AR`, ` ar `, `ar-SY` and `ar_SY` are all Arabic. Anything else is `None`.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim().to_ascii_lowercase();
        let language = text.split(['-', '_']).next()?;

        Self::ALL.into_iter().find(|locale| locale.code() == language)
    }

    /// Right-to-left languages, for clients that lay out text.
    pub fn is_rtl(self) -> bool {
        trans_in(self, "language.direction", &[]) == "rtl"
    }

    /// Supported languages a translated model may store besides its base columns.
    pub fn translatable() -> impl Iterator<Item = Locale> {
        Self::ALL.into_iter().filter(|locale| *locale != Self::DEFAULT)
    }
}

/// The language a request asks for: `x-locale`, then `Accept-Language`, then the default.
pub fn resolve(request: &Request) -> Locale {
    request
        .header(HEADER)
        .and_then(Locale::parse)
        .or_else(|| request.header("accept-language").and_then(from_accept_language))
        .unwrap_or(Locale::DEFAULT)
}

/// The best supported language in an `Accept-Language` value, by `q` weight (ties keep order).
pub fn from_accept_language(value: &str) -> Option<Locale> {
    let mut best: Option<(Locale, f32)> = None;

    for part in value.split(',') {
        let mut pieces = part.split(';');
        let tag = pieces.next().unwrap_or_default();
        let weight = pieces
            .find_map(|piece| piece.trim().strip_prefix("q="))
            .map_or(Some(1.0), |q| q.trim().parse::<f32>().ok());

        let (Some(locale), Some(weight)) = (Locale::parse(tag), weight) else {
            continue;
        };

        if weight > 0.0 && best.is_none_or(|(_, top)| weight > top) {
            best = Some((locale, weight));
        }
    }

    best.map(|(locale, _)| locale)
}

/// Remembers the request's language for [`current`]. Called by the `set_locale` middleware.
pub fn set_current(locale: Locale) {
    laravel::context::add(CONTEXT_KEY, locale.code().to_owned());
}

/// The current request's language, or the default when none was set (outside `/api`).
///
/// Must run inside the application (a request, command, job or `#[laravel::test]`).
pub fn current() -> Locale {
    laravel::context::get::<String>(CONTEXT_KEY)
        .and_then(|code| Locale::parse(&code))
        .unwrap_or(Locale::DEFAULT)
}

/// The translated message for an HTTP error status: `errors.not_found`, `errors.server_error`, ...
///
/// Every 5xx is `errors.server_error`, so internals never reach clients. A status without a key
/// uses its English reason phrase.
pub fn error_message(locale: Locale, status: laravel::prelude::StatusCode) -> String {
    if status.is_server_error() {
        return trans_in(locale, "errors.server_error", &[]);
    }

    let reason = status.canonical_reason().unwrap_or("Error");
    let key = format!("errors.{}", reason.to_ascii_lowercase().replace([' ', '-'], "_"));

    lookup(locale, &key).map_or_else(|| reason.to_owned(), str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_codes_and_regions() {
        assert_eq!(Locale::parse("ar"), Some(Locale::Ar));
        assert_eq!(Locale::parse(" AR "), Some(Locale::Ar));
        assert_eq!(Locale::parse("ar-SY"), Some(Locale::Ar));
        assert_eq!(Locale::parse("en_US"), Some(Locale::En));
        assert_eq!(Locale::parse("fr"), None);
        assert_eq!(Locale::parse(""), None);
    }

    #[test]
    fn accept_language_uses_weights() {
        assert_eq!(from_accept_language("ar-SY,ar;q=0.9,en;q=0.8"), Some(Locale::Ar));
        assert_eq!(from_accept_language("fr-FR, en;q=0.5, ar;q=0.7"), Some(Locale::Ar));
        assert_eq!(from_accept_language("ar;q=0, en"), Some(Locale::En));
        assert_eq!(from_accept_language("fr, de;q=0.9"), None);
        assert_eq!(from_accept_language("*"), None);
        assert_eq!(from_accept_language("ar;q=abc"), None);
    }

    #[test]
    fn codes_match_all() {
        let codes: Vec<&str> = Locale::ALL.iter().map(|locale| locale.code()).collect();
        assert_eq!(codes, Locale::CODES);
        assert_eq!(Locale::ALL[0], Locale::DEFAULT);
        assert!(Locale::Ar.is_rtl());
        assert!(!Locale::En.is_rtl());
    }

    #[test]
    fn error_messages_follow_the_language() {
        use laravel::prelude::StatusCode;

        assert_eq!(error_message(Locale::En, StatusCode::NOT_FOUND), "Not Found");
        assert_eq!(error_message(Locale::Ar, StatusCode::NOT_FOUND), "العنصر غير موجود");
        assert_eq!(error_message(Locale::En, StatusCode::BAD_GATEWAY), "Server Error");
        assert_eq!(error_message(Locale::En, StatusCode::IM_A_TEAPOT), "I'm a teapot");
    }
}
