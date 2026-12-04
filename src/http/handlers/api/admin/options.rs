//! `GET /api/admin/options/{resource}`: the same catalog as the public Options API, including
//! admin-only filters such as `publish`. Needs a bearer token and the resource's show permission.

use laravel::prelude::*;

use crate::http::api_base::{self, ApiResponse};
use crate::http::query_filter::{ExampleFilter, FilterSide, PermissionFilter, RoleFilter, UserFilter};
use crate::http::resources::FilterOptionsResource;

pub async fn examples() -> Json<ApiResponse<FilterOptionsResource>> {
    api_base::ok(FilterOptionsResource::from_catalog(
        ExampleFilter::CATALOG,
        FilterSide::Admin,
    ))
}

pub async fn roles() -> Json<ApiResponse<FilterOptionsResource>> {
    api_base::ok(FilterOptionsResource::from_catalog(
        RoleFilter::CATALOG,
        FilterSide::Admin,
    ))
}

pub async fn users() -> Json<ApiResponse<FilterOptionsResource>> {
    api_base::ok(FilterOptionsResource::from_catalog(
        UserFilter::CATALOG,
        FilterSide::Admin,
    ))
}

pub async fn permissions() -> Json<ApiResponse<FilterOptionsResource>> {
    api_base::ok(FilterOptionsResource::from_catalog(
        PermissionFilter::CATALOG,
        FilterSide::Admin,
    ))
}
