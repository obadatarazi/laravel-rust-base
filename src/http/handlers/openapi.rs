//! `GET /openapi.json`: the spec built live from `src/http/handlers/api/openapi`, so it can't be stale.
//! AromaCare equivalent: L5-Swagger's generated `api-docs.json`.

use laravel::prelude::*;
use serde_json::Value;

use crate::http::docs::openapi;

pub async fn show() -> Json<Value> {
    Json(openapi::document())
}
