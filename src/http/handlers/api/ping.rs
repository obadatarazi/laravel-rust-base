use laravel::prelude::*;

use crate::http::api_base::{self, ApiResponse};
use crate::http::resources::PingResource;

/// `GET /api/ping`: a cheap check that the API answers, in the success envelope.
pub async fn show() -> Json<ApiResponse<PingResource>> {
    api_base::ok(PingResource {
        status: "ok",
        app: laravel::config().app.name.clone(),
        framework: "laravel-rust",
        laravel_version: laravel::VERSION,
    })
}
