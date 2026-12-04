//! JSON for the Options API, AromaCare's `{label, value}` plus the filter `type` a form needs.

use serde::Serialize;
use serde_json::{Value, json};

use crate::http::query_filter::{
    FilterCatalog, FilterField, FilterLocation, FilterSide, FilterTarget, FilterType, LOCALE, catalogs,
};
use crate::i18n::{self, Locale};

/// `GET /api/options`: every resource that has a filter catalog.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterOptionsIndexResource {
    pub resources: Vec<FilterOptionsLink>,
}

/// Paths to one resource's website and admin catalogs.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterOptionsLink {
    pub resource: &'static str,
    pub website: String,
    pub admin: String,
}

impl Default for FilterOptionsIndexResource {
    fn default() -> Self {
        Self::new()
    }
}

impl FilterOptionsIndexResource {
    pub fn new() -> Self {
        Self {
            resources: catalogs()
                .iter()
                .copied()
                .map(|catalog| FilterOptionsLink {
                    resource: catalog.resource,
                    website: if catalog.website_list.is_empty() {
                        String::new()
                    } else {
                        catalog.website_options_path()
                    },
                    admin: catalog.admin_options_path(),
                })
                .collect(),
        }
    }
}

/// `GET /api/options/{resource}` and `GET /api/admin/options/{resource}`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterOptionsResource {
    pub resource: &'static str,
    pub list: &'static str,
    pub export: Option<&'static str>,
    pub options: String,
    pub example_query: String,
    pub example_url: String,
    pub locale: FilterFieldResource,
    pub filters: Vec<FilterFieldResource>,
    pub notes: Vec<String>,
}

impl FilterOptionsResource {
    pub fn from_catalog(catalog: FilterCatalog, side: FilterSide) -> Self {
        let list = catalog.list_path(side);
        let example_query = catalog.example_query(side, FilterTarget::List);
        let example_url = if example_query.is_empty() {
            list.to_owned()
        } else {
            format!("{list}?{example_query}")
        };
        let options = match side {
            FilterSide::Website => catalog.website_options_path(),
            FilterSide::Admin => catalog.admin_options_path(),
        };

        let mut notes = Vec::new();
        if side == FilterSide::Website {
            notes.push(i18n::trans("options.notes.website_published_only"));
        }
        if catalog.query_fields(side).any(|field| {
            field
                .search_columns
                .is_some_and(|columns| columns.contains(&"translations"))
        }) {
            notes.push(i18n::trans("options.notes.search_translations"));
        }
        notes.push(i18n::trans("options.notes.locale_is_header"));

        Self {
            resource: catalog.resource,
            list,
            export: catalog.export_path(side),
            options,
            example_query,
            example_url,
            locale: FilterFieldResource::from_field(LOCALE),
            filters: catalog
                .query_fields(side)
                .map(FilterFieldResource::from_field)
                .collect(),
            notes,
        }
    }
}

/// One field, ready for a client to render a control from `type` + `values`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterFieldResource {
    pub name: &'static str,
    pub label: String,
    #[serde(rename = "in")]
    pub location: FilterLocation,
    #[serde(rename = "type")]
    pub typ: FilterType,
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<OptionValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_columns: Option<&'static [&'static str]>,
    pub description: &'static str,
    pub used_on: &'static [FilterTarget],
}

impl FilterFieldResource {
    pub fn from_field(field: FilterField) -> Self {
        Self {
            name: field.name,
            label: field_label(field),
            location: field.location,
            typ: field.typ,
            required: field.required,
            default: field.default.map(|raw| typed_value(field, raw)),
            minimum: field.minimum,
            maximum: field.maximum,
            max_length: field.max_length,
            values: field.values.map(|values| {
                values
                    .iter()
                    .map(|value| OptionValue {
                        label: value_label(field, value),
                        value: typed_value(field, value),
                    })
                    .collect()
            }),
            search_columns: field.search_columns,
            description: field.description,
            used_on: field.used_on,
        }
    }
}

/// AromaCare's `{label, value}` pair.
#[derive(Debug, Serialize)]
pub struct OptionValue {
    pub label: String,
    pub value: Value,
}

fn field_label(field: FilterField) -> String {
    let key = if field.name == i18n::HEADER {
        "options.locale".to_owned()
    } else {
        format!("options.filters.{}", field.name)
    };
    i18n::trans(&key)
}

fn value_label(field: FilterField, value: &str) -> String {
    if field.name == i18n::HEADER
        && let Some(locale) = Locale::parse(value)
    {
        return i18n::trans_in(locale, "language.name", &[]);
    }

    let key = format!("options.{}.{}", field.name, value);
    let translated = i18n::trans(&key);
    if translated == key {
        value.to_owned()
    } else {
        translated
    }
}

fn typed_value(field: FilterField, raw: &str) -> Value {
    match field.typ {
        FilterType::Integer => json!(raw.parse::<i64>().unwrap_or(0)),
        FilterType::Boolean => json!(raw == "true"),
        FilterType::String | FilterType::Enum | FilterType::Date => json!(raw),
    }
}
