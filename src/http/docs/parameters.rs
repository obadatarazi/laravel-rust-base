//! Shared parameters, AromaCare's `app/Http/Docs/Parameters.php`.
//!
//! Built from [`crate::http::query_filter::catalog`] so OpenAPI stays in sync with the Options API.
//! [`SHARED`] becomes `components.parameters`; operations `$ref` them. A resource's own parameters
//! (`sort` values, `publish`, the search columns) come from that resource's [`FilterCatalog`].

use api_openapi::{Kind, Location, Param};

use crate::http::query_filter::{
    self, FilterCatalog, FilterField, FilterLocation, FilterSide, FilterTarget, FilterType,
};

/// One OpenAPI parameter from a catalog field.
pub const fn param(field: &FilterField) -> Param {
    Param {
        name: field.name,
        location: match field.location {
            FilterLocation::Query => Location::Query,
            FilterLocation::Header => Location::Header,
        },
        kind: kind(field),
        description: field.description,
        example: field.example,
        required: field.required,
    }
}

const fn kind(field: &FilterField) -> Kind {
    match field.typ {
        FilterType::String | FilterType::Date => Kind::String,
        FilterType::Integer => Kind::Integer,
        FilterType::Boolean => Kind::Boolean,
        FilterType::Enum => Kind::Enum(match field.values {
            Some(values) => values,
            None => &[],
        }),
    }
}

pub const PAGE: Param = param(&query_filter::PAGE);
pub const LIMIT: Param = param(&query_filter::LIMIT);
pub const DIRECTION: Param = param(&query_filter::DIRECTION);
pub const SEARCH: Param = param(&query_filter::SEARCH);
pub const X_LOCALE: Param = param(&query_filter::LOCALE);

pub const SHARED: [Param; 5] = [PAGE, LIMIT, DIRECTION, SEARCH, X_LOCALE];

/// On every operation: the language header.
pub const COMMON: [Param; 1] = [X_LOCALE];

/// On every response: the language the API answered in.
pub const COMMON_HEADERS: [(&str, &str); 1] = [(
    "Content-Language",
    "The language of the messages and translated content (`en` or `ar`).",
)];

/// Query parameters a list or export operation should document, from the resource catalog.
pub fn query_params(catalog: FilterCatalog, side: FilterSide, target: FilterTarget) -> Vec<Param> {
    catalog
        .fields_for(side, target)
        .filter(|field| field.location == FilterLocation::Query)
        .map(|field| param(&field))
        .collect()
}
