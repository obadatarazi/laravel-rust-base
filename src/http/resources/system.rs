use serde::Serialize;

use crate::i18n::Locale;

/// `GET /api/ping` data.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PingResource {
    pub status: &'static str,
    pub app: String,
    pub framework: &'static str,
    pub laravel_version: &'static str,
}

/// `GET /api/version` body. Kept exactly as the scaffold returns it.
#[derive(Debug, Serialize)]
pub struct VersionResource {
    pub laravel: &'static str,
}

/// `GET /api/locales` data.
#[derive(Debug, Serialize)]
pub struct LocalesResource {
    /// The language this request got (`x-locale`, then `Accept-Language`, then `default`).
    pub current: Locale,
    pub default: Locale,
    pub fallback: Locale,
    /// The request header that picks the language.
    pub header: &'static str,
    pub supported: Vec<LocaleResource>,
}

/// One supported language.
#[derive(Debug, Serialize)]
pub struct LocaleResource {
    pub code: Locale,
    /// The language's own name (`العربية`).
    pub name: String,
    /// `ltr` or `rtl`.
    pub direction: &'static str,
}
