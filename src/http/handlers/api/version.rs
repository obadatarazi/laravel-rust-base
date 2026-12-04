use laravel::prelude::*;

use crate::http::resources::VersionResource;

/// `GET /api/version`, kept in the scaffold's original shape.
pub async fn show() -> Json<VersionResource> {
    Json(VersionResource {
        laravel: laravel::VERSION,
    })
}
