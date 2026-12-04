//! Filter metadata a client can use to render a filter form.
//!
//! AromaCare exposes allowed values at `GET /api/options/{resource}` and
//! `GET /api/options/{resource}/{field}` as `{label, value}` (see `OptionController`). This catalog
//! is the same idea, plus the **type** of every list/export filter (page, limit, sort, direction,
//! search, and resource filters such as `publish`) so a client does not have to guess.
//!
//! One [`FilterCatalog`] per resource is the source of truth for:
//! - `GET /api/options/{resource}` and `GET /api/admin/options/{resource}`;
//! - the OpenAPI query parameters on list and export (via `src/http/docs/parameters.rs`).
//!
//! `x-locale` is documented as a header on the catalog, never as a query filter.

use serde::Serialize;

use super::{Direction, MAX_PAGE_LIMIT};
use crate::i18n::{self, Locale};

/// JSON `type` for a filter field, so a client can pick the right control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FilterType {
    String,
    Integer,
    Boolean,
    Enum,
    Date,
}

/// Where the client sends the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterLocation {
    Query,
    Header,
}

/// Which endpoints honor this query filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterTarget {
    List,
    Export,
}

/// Website (public) or admin catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterSide {
    Website,
    Admin,
}

/// One filterable field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterField {
    pub name: &'static str,
    pub location: FilterLocation,
    pub typ: FilterType,
    pub description: &'static str,
    /// JSON text for typed values (`1`, `true`), plain text for strings.
    pub example: &'static str,
    pub required: bool,
    pub default: Option<&'static str>,
    pub minimum: Option<i64>,
    pub maximum: Option<i64>,
    pub max_length: Option<u64>,
    pub values: Option<&'static [&'static str]>,
    /// Columns `search` matches, when this is the search field.
    pub search_columns: Option<&'static [&'static str]>,
    pub used_on: &'static [FilterTarget],
    pub on_website: bool,
    pub on_admin: bool,
}

impl FilterField {
    pub fn applies(self, side: FilterSide, target: FilterTarget) -> bool {
        let on_side = match side {
            FilterSide::Website => self.on_website,
            FilterSide::Admin => self.on_admin,
        };

        on_side && self.used_on.contains(&target)
    }
}

/// Everything a client needs to filter one resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilterCatalog {
    pub resource: &'static str,
    pub website_list: &'static str,
    pub admin_list: &'static str,
    pub export: Option<&'static str>,
    pub fields: &'static [FilterField],
}

impl FilterCatalog {
    pub fn list_path(self, side: FilterSide) -> &'static str {
        match side {
            FilterSide::Website => self.website_list,
            FilterSide::Admin => self.admin_list,
        }
    }

    pub fn export_path(self, side: FilterSide) -> Option<&'static str> {
        match side {
            FilterSide::Website => None,
            FilterSide::Admin => self.export,
        }
    }

    pub fn fields_for(self, side: FilterSide, target: FilterTarget) -> impl Iterator<Item = FilterField> {
        self.fields
            .iter()
            .copied()
            .filter(move |field| field.applies(side, target))
    }

    pub fn query_fields(self, side: FilterSide) -> impl Iterator<Item = FilterField> {
        self.fields.iter().copied().filter(move |field| {
            field.location == FilterLocation::Query
                && match side {
                    FilterSide::Website => field.on_website,
                    FilterSide::Admin => field.on_admin,
                }
        })
    }

    pub fn field(self, name: &str) -> Option<FilterField> {
        self.fields.iter().copied().find(|field| field.name == name)
    }

    pub fn website_options_path(self) -> String {
        format!("/api/options/{}", self.resource)
    }

    pub fn admin_options_path(self) -> String {
        format!("/api/admin/options/{}", self.resource)
    }

    /// A sample query string a client can send, using each field's example value.
    pub fn example_query(self, side: FilterSide, target: FilterTarget) -> String {
        self.fields_for(side, target)
            .filter(|field| field.location == FilterLocation::Query)
            .map(|field| format!("{}={}", field.name, field.example))
            .collect::<Vec<_>>()
            .join("&")
    }
}

/// Every resource catalog, in the order `GET /api/options` lists them. Add a new resource's
/// `CATALOG` here (and a route + OpenAPI operation) when you copy the example resource.
pub fn catalogs() -> &'static [FilterCatalog] {
    &[
        crate::http::query_filter::ExampleFilter::CATALOG,
        crate::http::query_filter::RoleFilter::CATALOG,
        crate::http::query_filter::UserFilter::CATALOG,
        crate::http::query_filter::PermissionFilter::CATALOG,
    ]
}

/// Page number. `paginate` reads `?page=` itself (pagination guide); it is not a filter struct field.
pub const PAGE: FilterField = FilterField {
    name: "page",
    location: FilterLocation::Query,
    typ: FilterType::Integer,
    description: "Filter: page number, starting at 1. Invalid values fall back to 1. List only (not export).",
    example: "1",
    required: false,
    default: Some("1"),
    minimum: Some(1),
    maximum: None,
    max_length: None,
    values: None,
    search_columns: None,
    used_on: &[FilterTarget::List],
    on_website: true,
    on_admin: true,
};

/// Items per page.
pub const LIMIT: FilterField = FilterField {
    name: "limit",
    location: FilterLocation::Query,
    typ: FilterType::Integer,
    description: "Filter: items per page, 1 to 200 (default 10). A larger value is served at 200; invalid values are ignored. Read the real value from pagination.limit. List only (not export).",
    example: "10",
    required: false,
    default: Some("10"),
    minimum: Some(1),
    maximum: Some(MAX_PAGE_LIMIT as i64),
    max_length: None,
    values: None,
    search_columns: None,
    used_on: &[FilterTarget::List],
    on_website: true,
    on_admin: true,
};

/// Sort direction, used with `sort`.
pub const DIRECTION: FilterField = FilterField {
    name: "direction",
    location: FilterLocation::Query,
    typ: FilterType::Enum,
    description: "Filter: sort direction, used with sort. Default desc. Other values are ignored.",
    example: "desc",
    required: false,
    default: Some("desc"),
    minimum: None,
    maximum: None,
    max_length: None,
    values: Some(Direction::VALUES),
    search_columns: None,
    used_on: &[FilterTarget::List, FilterTarget::Export],
    on_website: true,
    on_admin: true,
};

/// Generic search (OpenAPI shared parameter). A resource catalog should use [`search`] so
/// `searchColumns` is filled in for the Options API.
pub const SEARCH: FilterField = FilterField {
    name: "search",
    location: FilterLocation::Query,
    typ: FilterType::String,
    description: "Filter: free-text search over the resource's search columns (see this resource's Options API `searchColumns`; those include translations when the resource has them). Values over 100 characters are ignored.",
    example: "hello",
    required: false,
    default: None,
    minimum: None,
    maximum: None,
    max_length: Some(100),
    values: None,
    search_columns: None,
    used_on: &[FilterTarget::List, FilterTarget::Export],
    on_website: true,
    on_admin: true,
};

/// Language header, never a query filter. Attached to every Options response as `locale`.
pub const LOCALE: FilterField = FilterField {
    name: i18n::HEADER,
    location: FilterLocation::Header,
    typ: FilterType::Enum,
    description: "Response language. This is a header, not a query filter. Without it (or with an unsupported value) `Accept-Language` decides, then `en`. A region such as `ar-SY` counts as `ar`. Changes error and validation messages, and translated content where the resource has it. The response says which language it used in `Content-Language`.",
    example: "ar",
    required: false,
    default: Some("en"),
    minimum: None,
    maximum: None,
    max_length: None,
    values: Some(Locale::CODES),
    search_columns: None,
    used_on: &[],
    on_website: true,
    on_admin: true,
};

/// A resource's `sort` parameter from its allowed columns.
pub const fn sort(columns: &'static [&'static str], default: &'static str) -> FilterField {
    FilterField {
        name: "sort",
        location: FilterLocation::Query,
        typ: FilterType::Enum,
        description: "Filter: column to sort by. Allowed values are listed on this field (and on the Options API). Other values are ignored. When omitted, results are ordered by id descending.",
        example: default,
        required: false,
        default: Some(default),
        minimum: None,
        maximum: None,
        max_length: None,
        values: Some(columns),
        search_columns: None,
        used_on: &[FilterTarget::List, FilterTarget::Export],
        on_website: true,
        on_admin: true,
    }
}

/// A resource's `search` parameter, with the columns it actually matches.
pub const fn search(columns: &'static [&'static str]) -> FilterField {
    FilterField {
        search_columns: Some(columns),
        description: "Filter: free-text search. Matches the columns in searchColumns (including translations when listed). Values over 100 characters are ignored.",
        ..SEARCH
    }
}

/// Admin-only published/draft filter.
pub const PUBLISH: FilterField = FilterField {
    name: "publish",
    location: FilterLocation::Query,
    typ: FilterType::Boolean,
    description: "Filter: only published (true) or only drafts (false). Invalid values are ignored. Admin list and export only; the website list is always published and does not accept this parameter.",
    example: "true",
    required: false,
    default: None,
    minimum: None,
    maximum: None,
    max_length: None,
    values: Some(&["true", "false"]),
    search_columns: None,
    used_on: &[FilterTarget::List, FilterTarget::Export],
    on_website: false,
    on_admin: true,
};

/// Sanity check: the shared numeric caps stay in sync with [`DEFAULT_PAGE_LIMIT`] / [`MAX_PAGE_LIMIT`].
#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::query_filter::DEFAULT_PAGE_LIMIT;

    #[test]
    fn shared_defaults_match_the_constants() {
        assert_eq!(LIMIT.default, Some("10"));
        assert_eq!(LIMIT.maximum, Some(MAX_PAGE_LIMIT as i64));
        assert_eq!(DEFAULT_PAGE_LIMIT, 10);
        assert_eq!(DIRECTION.default, Some("desc"));
        assert_eq!(DIRECTION.values, Some(Direction::VALUES));
        assert_eq!(LOCALE.location, FilterLocation::Header);
        const {
            assert!(!PUBLISH.on_website);
        }
        assert!(PAGE.applies(FilterSide::Website, FilterTarget::List));
        assert!(!PAGE.applies(FilterSide::Website, FilterTarget::Export));
        assert!(!PUBLISH.applies(FilterSide::Website, FilterTarget::List));
        assert!(PUBLISH.applies(FilterSide::Admin, FilterTarget::Export));
    }
}
