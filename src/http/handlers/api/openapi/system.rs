//! `GET /api/ping` (`ping.rs`), `GET /api/locales` (`locales.rs`) and `GET /api/version` (`version.rs`).

use api_openapi::{Group, Module, Operation, Success};

use crate::http::docs::schemas::{LOCALES, PING, VERSION};

pub fn module() -> Module {
    Module::new(
        "System",
        "Liveness, languages and version. `/up` (Laravel's HTML health page) is outside the API and not listed.",
    )
    .operation(
        Operation::get(
            "/api/ping",
            "system.ping",
            Success::One {
                status: 200,
                description: "The app is up.",
                schema: &PING,
                group: Group::Details,
            },
        )
        .summary("Ping")
        .description("Answers in the success envelope when the app is up. Does not check the database."),
    )
    .operation(
        Operation::get(
            "/api/locales",
            "system.locales",
            Success::One {
                status: 200,
                description: "Supported languages.",
                schema: &LOCALES,
                group: Group::Details,
            },
        )
        .summary("Languages")
        .description("The supported languages (code, own name, text direction), the default and fallback, and `current`: the language this request got from `x-locale` / `Accept-Language`."),
    )
    .operation(
        Operation::get("/api/version", "system.version", Success::Raw { schema: &VERSION })
            .summary("Laravel for Rust version")
            .description("Scaffold route, kept in its raw shape (no envelope)."),
    )
}
