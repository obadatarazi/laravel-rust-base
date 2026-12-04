//! List filters read from the query string, AromaCare's `app/Http/QueryFilter`.
//!
//! AromaCare's `QueryFilter` base validates `$validationArray`, calls one method per filter name,
//! and applies an allow-listed sort. Here each `XFilter` is a `#[laravel::query]` struct:
//!
//! - its fields are the allowed filters (unknown or invalid values are dropped, not fatal);
//! - its `sort` field is an enum, so only listed columns can ever reach `ORDER BY`;
//! - its `apply` method adds the conditions and ordering to a model query;
//! - [`QueryFilter`] gives it `limit()` (default 10, capped at 200) and `direction()`.
//!
//! `page` is read by `paginate` itself from `?page=`, as the pagination guide documents.
//!
//! [`catalog`] is the source of truth for every filterable field (name, type, defaults, allowed
//! values). `GET /api/options/{resource}` and `GET /api/admin/options/{resource}` return it, and
//! the OpenAPI query parameters are generated from the same catalog so they cannot drift.

mod catalog;
mod example_filter;
mod permission_filter;
mod role_filter;
mod user_filter;

use laravel::prelude::*;
use serde::{Deserialize, Serialize};

pub use catalog::{
    DIRECTION, FilterCatalog, FilterField, FilterLocation, FilterSide, FilterTarget, FilterType, LIMIT, LOCALE, PAGE,
    PUBLISH, SEARCH, catalogs,
};
pub use example_filter::{ExampleFilter, ExampleSort};
pub use permission_filter::{PermissionFilter, PermissionSort};
pub use role_filter::{RoleFilter, RoleSort};
pub use user_filter::{UserFilter, UserSort};

/// AromaCare's `BaseService::MAX_PAGE_LIMIT`.
pub const MAX_PAGE_LIMIT: u64 = 200;

/// AromaCare's default `limit` when a client sends none.
pub const DEFAULT_PAGE_LIMIT: u64 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Asc,
    #[default]
    Desc,
}

impl Direction {
    /// Wire names, in the same order as the variants. The Options API and OpenAPI both use this.
    pub const VALUES: &'static [&'static str] = &["asc", "desc"];
}

/// Behavior every list filter shares, AromaCare's `QueryFilter` base class.
pub trait QueryFilter {
    fn requested_limit(&self) -> Option<u64>;

    fn requested_direction(&self) -> Option<Direction>;

    fn limit(&self) -> u64 {
        self.requested_limit()
            .unwrap_or(DEFAULT_PAGE_LIMIT)
            .clamp(1, MAX_PAGE_LIMIT)
    }

    fn direction(&self) -> Direction {
        self.requested_direction().unwrap_or_default()
    }
}
