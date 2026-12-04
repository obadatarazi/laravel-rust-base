use api_openapi::{Body, Field, Group, Kind, Property, Schema};

use crate::i18n::Locale;

const ALWAYS: Option<Group> = None;
const LIST: Option<Group> = Some(Group::List);
const DETAILS: Option<Group> = Some(Group::Details);

const fn field(name: &'static str, kind: Kind, example: &'static str, only: Option<Group>) -> Property {
    Property {
        name,
        kind,
        example,
        only,
    }
}

/// Mirrors `crate::http::resources::ExampleResource` (admin).
pub const EXAMPLE: Schema = Schema {
    name: "Example",
    description: "An example as the admin API returns it. `title`/`description` are the default language (en); Details adds `translations` (every other language), whatever `x-locale` says. Optional `imagePath` / `imageUrl` come from the `public` disk.",
    properties: &[
        field("id", Kind::Integer, "1", ALWAYS),
        field("title", Kind::String, "First example", ALWAYS),
        field("slug", Kind::String, "first-example", ALWAYS),
        field("publish", Kind::Boolean, "true", ALWAYS),
        field("imagePath", Kind::Nullable(&Kind::String), "examples/abc.png", ALWAYS),
        field(
            "imageUrl",
            Kind::Nullable(&Kind::String),
            "/storage/examples/abc.png",
            ALWAYS,
        ),
        field("description", Kind::Nullable(&Kind::String), "Longer text", DETAILS),
        field("translations", Kind::Object, TRANSLATIONS_EXAMPLE, DETAILS),
        field("createdAt", Kind::DateTime, "2026-12-02T13:00:00Z", ALWAYS),
        field("updatedAt", Kind::DateTime, "2026-12-02T13:00:00Z", DETAILS),
    ],
};

/// `{ "<language>": { "title", "description" } }` for every language except the default.
const TRANSLATIONS_EXAMPLE: &str = r#"{"ar":{"title":"مثال أول","description":"نص أطول"}}"#;

/// Mirrors `crate::http::resources::website::ExampleResource`.
pub const WEBSITE_EXAMPLE: Schema = Schema {
    name: "WebsiteExample",
    description: "An example as the public website API returns it. `title`/`description` are in the request's language (`x-locale`) when the example has that translation, else in the default language; `locale` says which.",
    properties: &[
        field("id", Kind::Integer, "1", ALWAYS),
        field("title", Kind::String, "مثال أول", ALWAYS),
        field("slug", Kind::String, "first-example", ALWAYS),
        field("locale", Kind::Enum(Locale::CODES), "ar", ALWAYS),
        field(
            "imageUrl",
            Kind::Nullable(&Kind::String),
            "/storage/examples/abc.png",
            ALWAYS,
        ),
        field("description", Kind::Nullable(&Kind::String), "Longer text", DETAILS),
        // Website lists carry timestamps; website details don't.
        field("createdAt", Kind::DateTime, "2026-12-02T13:00:00Z", LIST),
        field("updatedAt", Kind::DateTime, "2026-12-02T13:00:00Z", LIST),
    ],
};

/// Mirrors `crate::http::requests::admin::StoreExampleRequest`.
pub const STORE_EXAMPLE: Body = Body {
    name: "StoreExampleRequest",
    description: "Create an example. The slug is made from the title. Send JSON without a file, or multipart/form-data when uploading `image`. Unknown fields are ignored (not rejected).",
    fields: &[
        Field {
            name: "title",
            kind: Kind::String,
            required: true,
            rules: "required, max 255 characters, unique",
            example: "First example",
        },
        Field {
            name: "description",
            kind: Kind::Nullable(&Kind::String),
            required: false,
            rules: "max 5000 characters",
            example: "Longer text",
        },
        Field {
            name: "publish",
            kind: Kind::Boolean,
            required: false,
            rules: "boolean; default false",
            example: "true",
        },
        Field {
            name: "image",
            kind: Kind::Binary,
            required: false,
            rules: "image (jpeg/png/gif/bmp/webp), max 2048 KB; use multipart/form-data",
            example: "cover.png",
        },
        Field {
            name: "translations",
            kind: Kind::Object,
            required: false,
            rules: "keys: languages other than the default (`ar`); each value: title required, max 255; description max 5000",
            example: TRANSLATIONS_EXAMPLE,
        },
    ],
    form: true,
    multipart: true,
};

/// Mirrors `crate::http::requests::admin::UpdateExampleRequest`. Fields left out keep their value.
pub const UPDATE_EXAMPLE: Body = Body {
    name: "UpdateExampleRequest",
    description: "Change an example. Send only the fields to change; a new title also changes the slug. Use multipart/form-data when uploading `image`. Unknown fields are ignored (not rejected).",
    fields: &[
        Field {
            name: "title",
            kind: Kind::String,
            required: false,
            rules: "if sent: not empty, max 255 characters, unique (ignoring this example)",
            example: "Renamed example",
        },
        Field {
            name: "description",
            kind: Kind::Nullable(&Kind::String),
            required: false,
            rules: "max 5000 characters; null clears it",
            example: "Longer text",
        },
        Field {
            name: "publish",
            kind: Kind::Boolean,
            required: false,
            rules: "boolean",
            example: "false",
        },
        Field {
            name: "image",
            kind: Kind::Binary,
            required: false,
            rules: "image (jpeg/png/gif/bmp/webp), max 2048 KB; replaces the current file",
            example: "cover.png",
        },
        Field {
            name: "removeImage",
            kind: Kind::Boolean,
            required: false,
            rules: "boolean; clears the image when true and no new `image` is sent",
            example: "true",
        },
        Field {
            name: "translations",
            kind: Kind::Object,
            required: false,
            rules: "keys: languages other than the default (`ar`); a value replaces that language (title required, max 255; description max 5000), `null` removes it, languages left out are kept",
            example: TRANSLATIONS_EXAMPLE,
        },
    ],
    form: true,
    multipart: true,
};
