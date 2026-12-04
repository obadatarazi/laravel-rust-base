//! The shared API engine, AromaCare's `ApiController` + `App\Traits\ApiResponser`.
//!
//! AromaCare controllers extend `ApiController` and set `$service`, `$resource`, and
//! `$permissionPrefix`; `baseIndex`, `baseShow`, `baseStore`, ... do the rest. Laravel for Rust
//! has no controller base class, so the same job is split into small generic pieces that every
//! handler calls:
//!
//! | AromaCare | Here |
//! | --- | --- |
//! | `successResponse($data, 200)` | [`ok`] |
//! | `successResponse($data, 201)` (`baseStore`) | [`created`] |
//! | `successPaginatedResponse` (`baseIndex`) | [`paginated`] |
//! | `$this->resource` + `setSerializedGroup` | [`ApiResource`] with a [`SerializedGroup`](crate::constant::SerializedGroup) |
//! | `baseBulkDestroy` result | [`BulkDeleteResult`] |
//! | `baseExport` / `CsvExportService` | [`Csv`] |
//! | `errorResponse` | [`ErrorResponse`], rendered by `crate::exceptions` |
//! | `$permissionPrefix` + `appendGeneralPermissions()` | `PermissionSection` + `ensure_permission` (enforced) per action in `src/routes/api.rs` |
//!
//! `serde_json` leaves Unicode and `/` unescaped by default, which is what AromaCare's
//! `JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES` flags do.

mod bulk;
mod csv;
mod resource;
mod responder;

pub use bulk::BulkDeleteResult;
pub use csv::Csv;
pub use resource::ApiResource;
pub use responder::{
    ApiResponse, ErrorResponse, PaginatedResponse, Pagination, created, ok, paginated, paginated_items, paginated_meta,
};
