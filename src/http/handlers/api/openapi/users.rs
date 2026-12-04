//! Docs for `/api/admin/users` and role assignment.

use api_openapi::{Action, Group, Kind, Module, Operation, Param, PermissionDoc, Resource, Side, Success};

use crate::constant::{Ability, Permission, PermissionSection};
use crate::http::docs::parameters;
use crate::http::docs::permission;
use crate::http::docs::schemas::{
    ADMIN_USER, ASSIGN_ROLES, BULK_DELETE, BULK_DELETE_RESULT, STORE_ADMIN_USER, UPDATE_ADMIN_USER,
};
use crate::http::query_filter::{FilterSide, FilterTarget, UserFilter};

fn can(ability: Ability) -> Option<PermissionDoc> {
    Some(permission(Permission::new(PermissionSection::User, ability)))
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
    let catalog = UserFilter::CATALOG;
    let list_params = parameters::query_params(catalog, FilterSide::Admin, FilterTarget::List);
    let export_query = parameters::query_params(catalog, FilterSide::Admin, FilterTarget::Export);

    Resource::new("users", "user")
        .tag("Users", "Admin user management. Create another admin here (not public self-registration). The last active super admin cannot be demoted, deactivated, deleted, or stripped of SUPER_ADMIN.")
        .key(Kind::Integer, "User id.", "1")
        .side(
            Side::admin("/api/admin", &ADMIN_USER)
                .actions(&Action::ALL)
                .list_params(&list_params)
                .store(&STORE_ADMIN_USER)
                .update(&UPDATE_ADMIN_USER)
                .permissions(admin_permission)
                .note(Action::Index, "Filter types come from GET /api/admin/options/users.")
                .note(Action::Store, "Password is a Password field and is not logged. Default is_admin and active are true.")
                .note(Action::Destroy, "The last active super admin cannot be deleted. Sessions of the deleted user are revoked."),
        )
        .operation(
            Operation::post(
                "/api/admin/users/bulk-delete",
                "admin.users.bulkDelete",
                Success::One {
                    status: 200,
                    description: "What was deleted.",
                    schema: &BULK_DELETE_RESULT,
                    group: Group::Details,
                },
            )
            .summary("Delete many users")
            .description("Deletes the ids that exist and reports the rest. Refuses the whole request if it would remove every remaining active super admin.")
            .body(&BULK_DELETE)
            .admin(can(Ability::Delete)),
        )
        .operation(
            Operation::get(
                "/api/admin/users/export",
                "admin.users.export",
                Success::File {
                    media_type: "text/csv",
                    description: "Every matching row. Columns: id, name, email, isAdmin, active, roles, createdAt, updatedAt.",
                    disposition: "attachment; filename=\"users-YYYYMMDD-HHMMSS.csv\" (UTC)",
                },
            )
            .summary("Export users as CSV")
            .description("Same filters as the admin list (see Parameters, and `GET /api/admin/options/users` for types), no paging.")
            .params(&export_query)
            .admin(can(Ability::Show)),
        )
        .operation(
            Operation::post(
                "/api/admin/users/{user}/roles",
                "admin.users.roles.assign",
                Success::One {
                    status: 200,
                    description: "The user with updated roles.",
                    schema: &ADMIN_USER,
                    group: Group::Details,
                },
            )
            .summary("Assign roles")
            .description("Attach roles by id. replace defaults to true (unlisted roles are detached). The last super admin cannot lose SUPER_ADMIN.")
            .params(&[Param::path("user", Kind::Integer, "User id.", "1")])
            .body(&ASSIGN_ROLES)
            .admin(can(Ability::Update)),
        )
        .operation(
            Operation::delete(
                "/api/admin/users/{user}/roles/{role}",
                "admin.users.roles.remove",
                Success::One {
                    status: 200,
                    description: "The user after the role was removed.",
                    schema: &ADMIN_USER,
                    group: Group::Details,
                },
            )
            .summary("Remove a role")
            .description("Detach one role. The last super admin cannot lose SUPER_ADMIN.")
            .params(&[
                Param::path("user", Kind::Integer, "User id.", "1"),
                Param::path("role", Kind::Integer, "Role id.", "1"),
            ])
            .admin(can(Ability::Update)),
        )
        .into_module()
}
