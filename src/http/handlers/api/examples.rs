//! `GET /api/examples`, `GET /api/examples/{example}`, `GET /api/examples/slug/{slug}`.
//!
//! AromaCare's website `XController`: published rows only, website resource, in the request's
//! language (`x-locale` / `Accept-Language`, see `src/i18n`).

use laravel::prelude::*;

use crate::actions;
use crate::constant::SerializedGroup;
use crate::http::api_base::{self, ApiResource, ApiResponse, PaginatedResponse};
use crate::http::query_filter::ExampleFilter;
use crate::http::resources::website::ExampleResource;
use crate::i18n;
use crate::models::Example;

pub async fn index(Query(filter): Query<ExampleFilter>) -> laravel::Result<Json<PaginatedResponse<ExampleResource>>> {
    let page = actions::examples::find_all_published(&filter, i18n::current()).await?;

    Ok(api_base::paginated(page, SerializedGroup::List))
}

pub async fn show(mut example: Example) -> laravel::Result<Json<ApiResponse<ExampleResource>>> {
    laravel::abort_unless(example.publish, 404)?;

    actions::examples::load_translation(&mut example, i18n::current()).await?;

    Ok(api_base::ok(ExampleResource::make(&example, SerializedGroup::Details)))
}
