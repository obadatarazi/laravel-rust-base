use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;

use super::ApiResource;
use crate::constant::SerializedGroup;

/// `{ "success": true, "message": null, "data": ... }`
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: Option<String>,
    pub data: T,
}

impl<T> ApiResponse<T> {
    pub fn new(data: T) -> Self {
        Self {
            success: true,
            message: None,
            data,
        }
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

/// `{ "success": true, "statusCode": 200, "pagination": { ... } }`
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResponse<T> {
    pub success: bool,
    pub status_code: u16,
    pub pagination: Pagination<T>,
}

/// `{ "page", "limit", "pages", "totalItems", "items" }`
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pagination<T> {
    pub page: u64,
    pub limit: u64,
    pub pages: u64,
    pub total_items: u64,
    pub items: Vec<T>,
}

/// `{ "success": false, "error": "...", "errors": { field: [messages] }? }`
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<serde_json::Value>,
}

impl ErrorResponse {
    pub fn new(error: impl Into<String>) -> Self {
        Self {
            success: false,
            error: error.into(),
            errors: None,
        }
    }

    pub fn with_errors(mut self, errors: serde_json::Value) -> Self {
        self.errors = Some(errors);
        self
    }
}

pub fn ok<T: Serialize>(data: T) -> Json<ApiResponse<T>> {
    Json(ApiResponse::new(data))
}

pub fn created<T: Serialize>(data: T) -> (StatusCode, Json<ApiResponse<T>>) {
    (StatusCode::CREATED, Json(ApiResponse::new(data)))
}

pub fn paginated<M, R>(page: Paginator<M>, group: SerializedGroup) -> Json<PaginatedResponse<R>>
where
    R: ApiResource<M>,
{
    let current = page.current_page();
    let limit = page.per_page();
    let total = page.total();
    let pages = if limit == 0 { 0 } else { total.div_ceil(limit) };

    let items = R::collection(&page.into_items(), group);

    Json(PaginatedResponse {
        success: true,
        status_code: 200,
        pagination: Pagination {
            page: current,
            limit,
            pages,
            total_items: total,
            items,
        },
    })
}

/// Paginated response when items are built asynchronously (roles and users load relations first).
pub fn paginated_items<M, T: Serialize>(page: Paginator<M>, items: Vec<T>) -> Json<PaginatedResponse<T>> {
    paginated_meta(page.current_page(), page.per_page(), page.total(), items)
}

pub fn paginated_meta<T: Serialize>(page: u64, limit: u64, total: u64, items: Vec<T>) -> Json<PaginatedResponse<T>> {
    let pages = if limit == 0 { 0 } else { total.div_ceil(limit) };

    Json(PaginatedResponse {
        success: true,
        status_code: 200,
        pagination: Pagination {
            page,
            limit,
            pages,
            total_items: total,
            items,
        },
    })
}
