//! Docs for the Options API: `GET /api/options`, `GET /api/options/examples`,
//! `GET /api/admin/options/examples`. Filter types come from each resource's `FilterCatalog`.

use api_openapi::{Group, Module, Operation, Success};

use crate::constant::{Ability, Permission, PermissionSection};
use crate::http::docs::permission;
use crate::http::docs::schemas::{FILTER_OPTIONS, OPTIONS_INDEX};

pub fn module() -> Module {
    let show = Some(permission(Permission::new(PermissionSection::Example, Ability::Show)));

    Module::new(
        "Options",
        "Filter catalogs. Call these first to learn every filter name, its type (string, integer, boolean, enum), allowed values, defaults, and whether it is a query parameter. `x-locale` is listed as a header, not a query filter. In Swagger UI, list/export query filters are also under each GET operation → Parameters. Try it out is enabled so you can send them.",
    )
    .operation(
        Operation::get(
            "/api/options",
            "options.index",
            Success::One {
                status: 200,
                description: "The option endpoints for every resource.",
                schema: &OPTIONS_INDEX,
                group: Group::Details,
            },
        )
        .summary("List option endpoints")
        .description("Public. Returns the website and admin catalog URLs for each resource. AromaCare's Options API lives under `/api/options/...` as well (enum and lookup values as `{label, value}`); this starter adds the filter `type` so a client can render a form."),
    )
    .operation(
        Operation::get(
            "/api/options/examples",
            "options.examples",
            Success::One {
                status: 200,
                description: "Website filter catalog for examples.",
                schema: &FILTER_OPTIONS,
                group: Group::Details,
            },
        )
        .summary("Example filters (website)")
        .description("Public. Every query filter `GET /api/examples` honors: page, limit, sort, direction, and search (including translations). The website list is always published, so `publish` is not listed. `locale` is the `x-locale` header. Example: `GET /api/examples?page=1&limit=10&sort=id&direction=desc&search=hello`."),
    )
    .operation(
        Operation::get(
            "/api/admin/options/examples",
            "admin.options.examples",
            Success::One {
                status: 200,
                description: "Admin filter catalog for examples.",
                schema: &FILTER_OPTIONS,
                group: Group::Details,
            },
        )
        .summary("Example filters (admin)")
        .description("Same shape as the website catalog, plus `publish` (boolean) and the export path. Honored by `GET /api/admin/examples` (list) and `GET /api/admin/examples/export` (same filters, no paging). Needs a bearer token and `PERMISSION_SHOW_EXAMPLE` (or `MANAGE_EXAMPLE`). Example: `GET /api/admin/examples?page=1&limit=10&sort=id&direction=desc&search=hello&publish=true`.")
        .admin(show),
    )
    .operation(
        Operation::get(
            "/api/admin/options/roles",
            "admin.options.roles",
            Success::One {
                status: 200,
                description: "Admin filter catalog for roles.",
                schema: &FILTER_OPTIONS,
                group: Group::Details,
            },
        )
        .summary("Role filters (admin)")
        .description("Every query filter `GET /api/admin/roles` honors, including export (same filters, no paging). Needs a bearer token and `PERMISSION_SHOW_ROLE` (or `MANAGE_ROLE`).")
        .admin(Some(permission(Permission::new(PermissionSection::Role, Ability::Show)))),
    )
    .operation(
        Operation::get(
            "/api/admin/options/users",
            "admin.options.users",
            Success::One {
                status: 200,
                description: "Admin filter catalog for users.",
                schema: &FILTER_OPTIONS,
                group: Group::Details,
            },
        )
        .summary("User filters (admin)")
        .description("Every query filter `GET /api/admin/users` honors, including export (same filters, no paging). Needs a bearer token and `PERMISSION_SHOW_USER` (or `MANAGE_USER`).")
        .admin(Some(permission(Permission::new(PermissionSection::User, Ability::Show)))),
    )
    .operation(
        Operation::get(
            "/api/admin/options/permissions",
            "admin.options.permissions",
            Success::One {
                status: 200,
                description: "Admin filter catalog for permissions.",
                schema: &FILTER_OPTIONS,
                group: Group::Details,
            },
        )
        .summary("Permission filters (admin)")
        .description("Every query filter `GET /api/admin/permissions` honors. Needs a bearer token and `PERMISSION_LIST`.")
        .admin(Some(permission(Permission::LIST))),
    )
}
