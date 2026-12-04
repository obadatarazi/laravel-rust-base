use api_openapi::{Kind, Property, Schema};

const fn field(name: &'static str, kind: Kind, example: &'static str) -> Property {
    Property {
        name,
        kind,
        example,
        only: None,
    }
}

/// Mirrors `crate::http::resources::PermissionResource`.
pub const PERMISSION: Schema = Schema {
    name: "Permission",
    description: "A known permission name. Permissions are defined in code (`Permission::all`), not a table, so there is no numeric id. `PERMISSION_LIST` gates this catalog.",
    properties: &[
        field("name", Kind::String, "PERMISSION_SHOW_USER"),
        field(
            "section",
            Kind::Enum(&["EXAMPLE", "ROLE", "USER", "PERMISSION_LIST"]),
            "USER",
        ),
        field("ability", Kind::String, "show"),
        field("description", Kind::String, "PERMISSION SHOW USER"),
    ],
};

/// Mirrors `crate::http::resources::PermissionBySectionResource`.
pub const PERMISSION_BY_SECTION: Schema = Schema {
    name: "PermissionBySection",
    description: "Every known permission, grouped by section, for role-assignment forms. AromaCare's `GET /api/admin/role/by-section`.",
    properties: &[field("sections", Kind::ArrayOf(&Kind::Object), SECTIONS_EXAMPLE)],
};

const SECTIONS_EXAMPLE: &str = r#"[{"section":"USER","permissions":[{"name":"PERMISSION_SHOW_USER","section":"USER","ability":"show","description":"PERMISSION SHOW USER"}]}]"#;
