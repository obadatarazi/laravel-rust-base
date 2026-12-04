//! `POST /api/admin/examples/bulk-delete`, AromaCare's `baseBulkDestroy`.

use laravel::prelude::*;

use crate::actions;
use crate::http::api_base::{self, ApiResponse, BulkDeleteResult};
use crate::http::requests::admin::BulkDeleteRequest;

pub async fn store(Valid(input): Valid<BulkDeleteRequest>) -> laravel::Result<Json<ApiResponse<BulkDeleteResult>>> {
    let result = actions::examples::bulk_delete(&input.ids).await?;

    Ok(api_base::ok(result))
}
