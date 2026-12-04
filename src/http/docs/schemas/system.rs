use api_openapi::{Kind, Property, Schema};

use crate::i18n::Locale;

const fn field(name: &'static str, kind: Kind, example: &'static str) -> Property {
    Property {
        name,
        kind,
        example,
        only: None,
    }
}

/// Mirrors `crate::http::resources::PingResource`.
pub const PING: Schema = Schema {
    name: "Ping",
    description: "The app is up and answering.",
    properties: &[
        field("status", Kind::String, "ok"),
        field("app", Kind::String, "Laravel"),
        field("framework", Kind::String, "laravel-rust"),
        field("laravelVersion", Kind::String, "0.1.4"),
    ],
};

/// Mirrors `crate::http::resources::LocalesResource`.
pub const LOCALES: Schema = Schema {
    name: "Locales",
    description: "The languages the API speaks. `current` is the one this request got.",
    properties: &[
        field("current", Kind::Enum(Locale::CODES), "ar"),
        field("default", Kind::Enum(Locale::CODES), "en"),
        field("fallback", Kind::Enum(Locale::CODES), "en"),
        field("header", Kind::String, "x-locale"),
        field(
            "supported",
            Kind::ArrayOf(&Kind::Object),
            r#"[{"code":"en","name":"English","direction":"ltr"},{"code":"ar","name":"العربية","direction":"rtl"}]"#,
        ),
    ],
};

/// Mirrors `crate::http::resources::VersionResource`.
pub const VERSION: Schema = Schema {
    name: "Version",
    description: "Laravel for Rust version (scaffold route, no envelope).",
    properties: &[field("laravel", Kind::String, "0.1.4")],
};
