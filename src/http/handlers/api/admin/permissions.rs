//! `/api/admin/permissions`: the known-permission catalog (AromaCare index + by-section).
//!
//! Permissions are defined in code (`Permission::all`). There is no create/update/delete API.

use laravel::prelude::*;

use crate::http::api_base::{self, ApiResponse, PaginatedResponse};
use crate::http::query_filter::PermissionFilter;
use crate::http::resources::{PermissionBySectionResource, PermissionResource};

pub async fn index(Query(filter): Query<PermissionFilter>) -> Json<PaginatedResponse<PermissionResource>> {
    let (page, limit, total, items) = filter.paginate();

    api_base::paginated_meta(page, limit, total, items)
}

/// `GET /api/admin/permissions/by-section`, AromaCare's `GET /api/admin/role/by-section`.
pub async fn by_section() -> Json<ApiResponse<PermissionBySectionResource>> {
    api_base::ok(PermissionBySectionResource::new(PermissionFilter::by_section()))
}
