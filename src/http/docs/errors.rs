//! The error responses `/api/*` really returns, as rendered by `src/exceptions/mod.rs`.
//!
//! Every status here was observed against the running app (see `features/openapi/README.md`),
//! and `tests/docs.rs` compares each example with a live response (500 excepted: the base has no
//! route that fails on purpose).

use api_openapi::{Area, ErrorDoc, ErrorPolicy, Operation};
use serde_json::{Value, json};

fn error(message: &str) -> Value {
    json!({ "success": false, "error": message })
}

/// Example bodies, also used by the tests.
pub fn examples() -> Vec<ErrorDoc> {
    vec![
        ErrorDoc {
            key: "BadRequest",
            status: 400,
            description: "The body is not valid JSON (or a form that can't be read).",
            schema: "Error",
            example: error("Bad Request"),
        },
        ErrorDoc {
            key: "Unauthenticated",
            status: 401,
            description: "No `Authorization: Bearer <token>` header, or the token is unknown, revoked or expired. Log in again.",
            schema: "Error",
            example: error("Unauthenticated."),
        },
        ErrorDoc {
            key: "InvalidCredentials",
            status: 401,
            description: "Wrong email or password (one message for both, so emails can't be probed).",
            schema: "Error",
            example: error("These credentials do not match our records."),
        },
        ErrorDoc {
            key: "AdminForbidden",
            status: 403,
            description: "No role grants the permission (example), or the user is not an admin (`Only admin users may use the admin API.`), or the admin is inactive (`This admin account is inactive.`), or the admin API is switched off (`ADMIN_API_ENABLED` is not `true`: `Forbidden`).",
            schema: "Error",
            example: error("You do not have permission to do this."),
        },
        ErrorDoc {
            key: "NotFound",
            status: 404,
            description: "No record for the route key, or it isn't published (website API). Also any unknown `/api` path.",
            schema: "Error",
            example: error("Not Found"),
        },
        ErrorDoc {
            key: "MethodNotAllowed",
            status: 405,
            description: "The path exists but not with this method; the `Allow` header lists the methods it answers.",
            schema: "Error",
            example: error("Method Not Allowed"),
        },
        ErrorDoc {
            key: "PayloadTooLarge",
            status: 413,
            description: "The body is over Laravel's 2 MB limit for JSON and forms; rejected before validation.",
            schema: "Error",
            example: error("Payload Too Large"),
        },
        ErrorDoc {
            key: "ValidationFailed",
            status: 422,
            description: "The body failed validation. `error` is the first message, `errors` lists every field.",
            schema: "ValidationError",
            example: json!({
                "success": false,
                "error": "The title field is required.",
                "errors": { "title": ["The title field is required."] },
            }),
        },
        ErrorDoc {
            key: "TooManyRequests",
            status: 429,
            description: "Too many failed logins for this email and IP (5 per minute), or more than 30 login calls a minute from this client. `Retry-After` says when to try again.",
            schema: "Error",
            example: error("Too Many Requests"),
        },
        ErrorDoc {
            key: "ServerError",
            status: 500,
            description: "Unexpected failure. Details are only in the server log.",
            schema: "Error",
            example: error("Server Error"),
        },
    ]
}

/// `POST /api/admin/auth/login`'s operation id (`src/http/handlers/api/openapi/admin_auth.rs`).
pub const LOGIN_OPERATION: &str = "admin.auth.login";

/// Which errors an operation can return.
fn rule(operation: &Operation) -> Vec<&'static str> {
    let mut keys = Vec::new();

    if operation.body.is_some() {
        keys.push("BadRequest");
    }

    if operation.authenticated {
        keys.push("Unauthenticated");
    }

    if operation.id == LOGIN_OPERATION {
        keys.push("InvalidCredentials");
    }

    if operation.area == Area::Admin {
        keys.push("AdminForbidden");
    }

    if operation.has_path_params() {
        keys.push("NotFound");
    }

    if operation.body.is_some() {
        keys.extend(["PayloadTooLarge", "ValidationFailed"]);
    }

    if operation.id == LOGIN_OPERATION {
        keys.push("TooManyRequests");
    }

    keys.push("ServerError");
    keys
}

/// `crate::http::api_base::ErrorResponse`.
fn schema(validation: bool) -> Value {
    let mut schema = json!({
        "type": "object",
        "required": ["success", "error"],
        "properties": {
            "success": { "type": "boolean", "const": false },
            "error": { "type": "string" },
        },
    });

    if validation {
        schema["required"] = json!(["success", "error", "errors"]);
        schema["properties"]["errors"] = json!({
            "type": "object",
            "description": "Field name → messages.",
            "additionalProperties": { "type": "array", "items": { "type": "string" } },
        });
    }

    schema
}

pub fn policy() -> ErrorPolicy {
    ErrorPolicy {
        schemas: vec![("Error", schema(false)), ("ValidationError", schema(true))],
        responses: examples(),
        rule,
    }
}
