use laravel::db::Builder;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::catalog::{self, FilterCatalog, FilterField};
use super::{Direction, QueryFilter};
use crate::models::{Example, ExampleTranslation};

/// `GET /api/examples` and `GET /api/admin/examples` filters, AromaCare's `XFilter`.
#[laravel::query]
#[derive(Debug, Serialize)]
pub struct ExampleFilter {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub publish: Option<bool>,
    pub sort: Option<ExampleSort>,
    pub direction: Option<Direction>,
    #[validate(min_value(1))]
    pub limit: Option<u64>,
}

/// The columns a client may sort by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExampleSort {
    Id,
    CreatedAt,
    Title,
}

impl ExampleSort {
    /// Wire names, in the same order as the variants. The Options API and OpenAPI both use this.
    pub const COLUMNS: &'static [&'static str] = &["id", "created_at", "title"];

    /// Used when the client omits `sort` (the query also always adds `id DESC` as a tie-breaker).
    pub const DEFAULT: &'static str = "id";
}

impl QueryFilter for ExampleFilter {
    fn requested_limit(&self) -> Option<u64> {
        self.limit
    }

    fn requested_direction(&self) -> Option<Direction> {
        self.direction
    }
}

impl ExampleFilter {
    /// Columns `?search=` matches, including every language's translations.
    pub const SEARCH_COLUMNS: &'static [&'static str] = &["title", "description", "translations"];

    pub const FIELDS: &'static [FilterField] = &[
        catalog::PAGE,
        catalog::LIMIT,
        catalog::sort(ExampleSort::COLUMNS, ExampleSort::DEFAULT),
        catalog::DIRECTION,
        catalog::search(Self::SEARCH_COLUMNS),
        catalog::PUBLISH,
    ];

    /// Source of truth for `GET /api/options/examples`, `GET /api/admin/options/examples`,
    /// and the list/export OpenAPI query parameters.
    pub const CATALOG: FilterCatalog = FilterCatalog {
        resource: "examples",
        website_list: "/api/examples",
        admin_list: "/api/admin/examples",
        export: Some("/api/admin/examples/export"),
        fields: Self::FIELDS,
    };

    pub fn apply(&self, query: Builder<Example>) -> Builder<Example> {
        let query = query
            .filter(
                // The base columns and every language, so `?search=` finds an example by its
                // Arabic title too.
                self.search.as_ref().map(|term| {
                    Example::title.contains(term)
                        | Example::description.contains(term)
                        | Example::translations.exists_where(
                            ExampleTranslation::title.contains(term) | ExampleTranslation::description.contains(term),
                        )
                }),
            )
            .filter(self.publish.map(|publish| Example::publish.eq(publish)));

        self.sorted(query).order_by(Example::id.desc())
    }

    fn sorted(&self, query: Builder<Example>) -> Builder<Example> {
        let descending = self.direction() == Direction::Desc;

        match (self.sort, descending) {
            (None, _) => query,
            (Some(ExampleSort::Id), true) => query.order_by(Example::id.desc()),
            (Some(ExampleSort::Id), false) => query.order_by(Example::id.asc()),
            (Some(ExampleSort::CreatedAt), true) => query.order_by(Example::created_at.desc()),
            (Some(ExampleSort::CreatedAt), false) => query.order_by(Example::created_at.asc()),
            (Some(ExampleSort::Title), true) => query.order_by(Example::title.desc()),
            (Some(ExampleSort::Title), false) => query.order_by(Example::title.asc()),
        }
    }
}
