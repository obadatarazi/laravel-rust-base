//! Docs for `/api/admin/roles` and role permission routes.

use api_openapi::{Action, Group, Kind, Method, Module, Operation, Param, PermissionDoc, Resource, Side, Success};

use crate::constant::{Ability, Permission, PermissionSection};
use crate::http::docs::parameters;
use crate::http::docs::permission;
use crate::http::docs::schemas::{
    BULK_DELETE, BULK_DELETE_RESULT, ROLE, ROLE_PERMISSION, STORE_ROLE, SYNC_ROLE_PERMISSIONS, UPDATE_ROLE,
};
use crate::http::query_filter::{FilterSide, FilterTarget, RoleFilter};

fn can(ability: Ability) -> Option<PermissionDoc> {
    Some(permission(Permission::new(PermissionSection::Role, ability)))
}

fn admin_permission(action: Action) -> Option<PermissionDoc> {
    can(match action {
        Action::Index | Action::Show => Ability::Show,
        Action::Store => Ability::Create,
        Action::Update => Ability::Update,
        Action::Destroy => Ability::Delete,
    })
}

pub fn module() -> Module {
    let catalog = RoleFilter::CATALOG;
    let list_params = parameters::query_params(catalog, FilterSide::Admin, FilterTarget::List);
    let export_query = parameters::query_params(catalog, FilterSide::Admin, FilterTarget::Export);

    Resource::new("roles", "role")
        .tag("Roles", "Admin role management. SUPER_ADMIN and other protected roles cannot be deleted or have their code changed. SUPER_ADMIN still grants every permission in code even if its permission rows are empty.")
        .key(Kind::Integer, "Role id.", "1")
        .side(
            Side::admin("/api/admin", &ROLE)
                .actions(&Action::ALL)
                .list_params(&list_params)
                .store(&STORE_ROLE)
                .update(&UPDATE_ROLE)
                .permissions(admin_permission)
                .note(Action::Index, "Filter types come from GET /api/admin/options/roles.")
                .note(Action::Destroy, "Protected or system roles (including SUPER_ADMIN) answer 422."),
        )
        .operation(
            Operation::post(
                "/api/admin/roles/bulk-delete",
                "admin.roles.bulkDelete",
                Success::One {
                    status: 200,
                    description: "What was deleted.",
                    schema: &BULK_DELETE_RESULT,
                    group: Group::Details,
                },
            )
            .summary("Delete many roles")
            .description("Deletes the ids that exist and reports the rest. Refuses the whole request if any of the found roles is protected (including SUPER_ADMIN).")
            .body(&BULK_DELETE)
            .admin(can(Ability::Delete)),
        )
        .operation(
            Operation::get(
                "/api/admin/roles/export",
                "admin.roles.export",
                Success::File {
                    media_type: "text/csv",
                    description: "Every matching row. Columns: id, code, name, protected, permissions, createdAt, updatedAt.",
                    disposition: "attachment; filename=\"roles-YYYYMMDD-HHMMSS.csv\" (UTC)",
                },
            )
            .summary("Export roles as CSV")
            .description("Same filters as the admin list (see Parameters, and `GET /api/admin/options/roles` for types), no paging.")
            .params(&export_query)
            .admin(can(Ability::Show)),
        )
        .operation(
            Operation::new(
                &[Method::Put],
                "/api/admin/roles/{role}/permissions",
                "admin.roles.permissions.sync",
                Success::One {
                    status: 200,
                    description: "The role with its new permission list.",
                    schema: &ROLE,
                    group: Group::Details,
                },
            )
            .summary("Replace role permissions")
            .description("Replaces the permission names attached to this role. Unknown names are rejected. Changing SUPER_ADMIN's rows does not remove its all-access bypass in code.")
            .params(&[Param::path("role", Kind::Integer, "Role id.", "1")])
            .body(&SYNC_ROLE_PERMISSIONS)
            .admin(can(Ability::Update)),
        )
        .operation(
            Operation::post(
                "/api/admin/roles/{role}/permissions",
                "admin.roles.permissions.attach",
                Success::One {
                    status: 200,
                    description: "The role with the permission attached.",
                    schema: &ROLE,
                    group: Group::Details,
                },
            )
            .summary("Attach a permission")
            .description("Adds one known permission name to the role.")
            .params(&[Param::path("role", Kind::Integer, "Role id.", "1")])
            .body(&ROLE_PERMISSION)
            .admin(can(Ability::Update)),
        )
        .operation(
            Operation::delete(
                "/api/admin/roles/{role}/permissions/{permission}",
                "admin.roles.permissions.detach",
                Success::One {
                    status: 200,
                    description: "The role after the permission was detached.",
                    schema: &ROLE,
                    group: Group::Details,
                },
            )
            .summary("Detach a permission")
            .description("Removes one permission name from the role.")
            .params(&[
                Param::path("role", Kind::Integer, "Role id.", "1"),
                Param::path("permission", Kind::String, "Permission name.", "PERMISSION_SHOW_EXAMPLE"),
            ])
            .admin(can(Ability::Update)),
        )
        .into_module()
}
