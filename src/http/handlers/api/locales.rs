//! `GET /api/locales`: the languages the API speaks and the one this request got.

use laravel::prelude::*;

use crate::http::api_base::{self, ApiResponse};
use crate::http::resources::{LocaleResource, LocalesResource};
use crate::i18n::{self, Locale};

pub async fn index() -> Json<ApiResponse<LocalesResource>> {
    api_base::ok(LocalesResource {
        current: i18n::current(),
        default: Locale::DEFAULT,
        fallback: Locale::FALLBACK,
        header: i18n::HEADER,
        supported: Locale::ALL
            .into_iter()
            .map(|locale| LocaleResource {
                code: locale,
                name: i18n::trans_in(locale, "language.name", &[]),
                direction: if locale.is_rtl() { "rtl" } else { "ltr" },
            })
            .collect(),
    })
}
