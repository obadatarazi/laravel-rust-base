//! `POST /api/admin/users/bulk-delete`, AromaCare's `baseBulkDestroy`.

use laravel::prelude::*;

use crate::actions::admin_auth;
use crate::http::api_base::{self, ApiResponse, BulkDeleteResult};
use crate::http::requests::admin::BulkDeleteRequest;

pub async fn store(Valid(input): Valid<BulkDeleteRequest>) -> laravel::Result<Json<ApiResponse<BulkDeleteResult>>> {
    let result = admin_auth::bulk_delete_users(&input.ids).await?;

    Ok(api_base::ok(result))
}
