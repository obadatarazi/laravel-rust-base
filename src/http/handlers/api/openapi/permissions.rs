//! Docs for `/api/admin/permissions` and `/api/admin/permissions/by-section`.

use api_openapi::{Action, Group, Module, Operation, PermissionDoc, Resource, Side, Success};

use crate::constant::Permission;
use crate::http::docs::parameters;
use crate::http::docs::permission;
use crate::http::docs::schemas::{PERMISSION, PERMISSION_BY_SECTION};
use crate::http::query_filter::{FilterSide, FilterTarget, PermissionFilter};

fn list_permission(_: Action) -> Option<PermissionDoc> {
    Some(permission(Permission::LIST))
}

pub fn module() -> Module {
    let catalog = PermissionFilter::CATALOG;
    let list_params = parameters::query_params(catalog, FilterSide::Admin, FilterTarget::List);

    Resource::new("permissions", "permission")
        .tag(
            "Permissions",
            "The catalog of permission names the app knows (`Permission::all`). AromaCare lists these at `GET /api/admin/permissions` (index only — there is no create, update, or delete). `PERMISSION_LIST` is required. Use these names when attaching permissions to a role.",
        )
        .side(
            Side::admin("/api/admin", &PERMISSION)
                .actions(&[Action::Index])
                .list_params(&list_params)
                .permissions(list_permission)
                .note(Action::Index, "Filter types come from GET /api/admin/options/permissions. Permissions are not stored as rows; this list is generated from the Permission enum."),
        )
        .operation(
            Operation::get(
                "/api/admin/permissions/by-section",
                "admin.permissions.bySection",
                Success::One {
                    status: 200,
                    description: "Permissions grouped by section.",
                    schema: &PERMISSION_BY_SECTION,
                    group: Group::Details,
                },
            )
            .summary("List permissions by section")
            .description("AromaCare's `GET /api/admin/role/by-section`: every known permission, grouped by section, for role forms. Needs a bearer token and `PERMISSION_LIST`.")
            .admin(Some(permission(Permission::LIST))),
        )
        .into_module()
}
