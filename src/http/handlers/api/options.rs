//! `GET /api/options` and `GET /api/options/{resource}`, AromaCare's public `OptionController`
//! (under `/api/options/...`). This starter returns a full filter catalog (name, type, values,
//! defaults) so a client can render a filter form without guessing query parameters.

use laravel::prelude::*;

use crate::http::api_base::{self, ApiResponse};
use crate::http::query_filter::{ExampleFilter, FilterSide};
use crate::http::resources::{FilterOptionsIndexResource, FilterOptionsResource};

pub async fn index() -> Json<ApiResponse<FilterOptionsIndexResource>> {
    api_base::ok(FilterOptionsIndexResource::new())
}

pub async fn examples() -> Json<ApiResponse<FilterOptionsResource>> {
    api_base::ok(FilterOptionsResource::from_catalog(
        ExampleFilter::CATALOG,
        FilterSide::Website,
    ))
}
