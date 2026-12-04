use api_openapi::{Body, Field, Kind, Property, Schema};

const fn field(name: &'static str, kind: Kind, example: &'static str) -> Property {
    Property {
        name,
        kind,
        example,
        only: None,
    }
}

/// Mirrors `crate::http::api_base::Pagination`, AromaCare's `Pagination` schema. The generator
/// replaces `items` with an array of the listed resource.
pub const PAGINATION: Schema = Schema {
    name: "Pagination",
    description: "The pagination object of every list response.",
    properties: &[
        field("page", Kind::Integer, "1"),
        field("limit", Kind::Integer, "10"),
        field("pages", Kind::Integer, "3"),
        field("totalItems", Kind::Integer, "25"),
        field("items", Kind::ArrayOf(&Kind::Object), "[]"),
    ],
};

/// Mirrors `crate::http::api_base::BulkDeleteResult`, AromaCare's `BulkSchema`.
pub const BULK_DELETE_RESULT: Schema = Schema {
    name: "BulkDeleteResult",
    description: "What a bulk delete removed and what it could not find.",
    properties: &[
        field("deletedCount", Kind::Integer, "2"),
        field("deletedIds", Kind::ArrayOf(&Kind::Integer), "[1, 2]"),
        field("notFoundIds", Kind::ArrayOf(&Kind::Integer), "[3]"),
    ],
};

/// Mirrors `crate::http::requests::admin::BulkDeleteRequest` (shared by every resource).
pub const BULK_DELETE: Body = Body {
    name: "BulkDeleteRequest",
    description: "Ids to delete. Ids that don't exist are reported in notFoundIds. Send JSON (a form needs `ids[]=1&ids[]=2`).",
    fields: &[Field {
        name: "ids",
        kind: Kind::ArrayOf(&Kind::Integer),
        required: true,
        rules: "required, 1 to 500 items, no duplicates, each at least 1",
        example: "[1, 2, 3]",
    }],
    // A form works too, but only with `ids[]=1&ids[]=2`, which OpenAPI can't describe; JSON only.
    form: false,
    multipart: false,
};
