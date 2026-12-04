//! Options API schemas, mirroring `FilterOptionsIndexResource` and `FilterOptionsResource`.

use api_openapi::{Kind, Property, Schema};

const fn field(name: &'static str, kind: Kind, example: &'static str) -> Property {
    Property {
        name,
        kind,
        example,
        only: None,
    }
}

const LOCALE_EXAMPLE: &str = r#"{
  "name": "x-locale",
  "label": "Language",
  "in": "header",
  "type": "enum",
  "required": false,
  "default": "en",
  "values": [
    {"label": "English", "value": "en"},
    {"label": "العربية", "value": "ar"}
  ],
  "description": "Response language. This is a header, not a query filter.",
  "usedOn": []
}"#;

/// `GET /api/options`.
pub const OPTIONS_INDEX: Schema = Schema {
    name: "OptionsIndex",
    description: "The Options API endpoints a client should call to learn each resource's filters and their types.",
    properties: &[field(
        "resources",
        Kind::ArrayOf(&Kind::Object),
        r#"[{"resource":"examples","website":"/api/options/examples","admin":"/api/admin/options/examples"}]"#,
    )],
};

/// `GET /api/options/examples` and `GET /api/admin/options/examples`.
pub const FILTER_OPTIONS: Schema = Schema {
    name: "FilterOptions",
    description: "Every filterable field for one resource, with the type a client needs to render a filter form. Query filters are under `filters`. `locale` is the `x-locale` header, not a query filter. `usedOn` is `list` and/or `export`.",
    properties: &[
        field("resource", Kind::String, "examples"),
        field("list", Kind::String, "/api/examples"),
        field("export", Kind::Nullable(&Kind::String), "null"),
        field("options", Kind::String, "/api/options/examples"),
        field(
            "exampleQuery",
            Kind::String,
            "page=1&limit=10&sort=id&direction=desc&search=hello",
        ),
        field(
            "exampleUrl",
            Kind::String,
            "/api/examples?page=1&limit=10&sort=id&direction=desc&search=hello",
        ),
        field("locale", Kind::Object, LOCALE_EXAMPLE),
        field("filters", Kind::ArrayOf(&Kind::Object), format_example()),
        field(
            "notes",
            Kind::ArrayOf(&Kind::String),
            r#"["The website list only returns published examples.","Search also matches translations.","x-locale is a header, not a query filter."]"#,
        ),
    ],
};

/// `filters` example: a literal array is easier to read in Swagger than a format! const.
const fn format_example() -> &'static str {
    r#"[{"name":"page","label":"Page","in":"query","type":"integer","required":false,"default":1,"minimum":1,"description":"Filter: page number, starting at 1.","usedOn":["list"]},{"name":"limit","label":"Items per page","in":"query","type":"integer","required":false,"default":10,"minimum":1,"maximum":200,"description":"Filter: items per page, 1 to 200 (default 10).","usedOn":["list"]},{"name":"sort","label":"Sort by","in":"query","type":"enum","required":false,"default":"id","values":[{"label":"Id","value":"id"},{"label":"Created at","value":"created_at"},{"label":"Title","value":"title"}],"description":"Filter: column to sort by.","usedOn":["list","export"]},{"name":"direction","label":"Sort direction","in":"query","type":"enum","required":false,"default":"desc","values":[{"label":"Ascending","value":"asc"},{"label":"Descending","value":"desc"}],"description":"Filter: sort direction. Default desc.","usedOn":["list","export"]},{"name":"search","label":"Search","in":"query","type":"string","required":false,"maxLength":100,"searchColumns":["title","description","translations"],"description":"Filter: free-text search. Matches searchColumns, including translations.","usedOn":["list","export"]}]"#
}
