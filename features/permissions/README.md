# permissions — Roles and permissions (included, enforced)

AromaCare: `App\Constant\PermissionType` (`BRAND,MANAGE_BRAND`, ...), `$permissionPrefix`,
`ApiController::appendGeneralPermissions()`, spatie/laravel-permission (`roles`,
`role_has_permissions`, `model_has_roles`, `permission:` middleware), `RoleCode::SuperAdmin`
synced with every permission by `UpdateRolesCommand`.

**Base:** the same names and the same "which permission does each action need" lists,
enforced on every admin action.

| AromaCare | Here |
| --- | --- |
| `PermissionType::getSection()` / `$permissionPrefix` | `PermissionSection` (`src/constant/permission_type.rs`) |
| `MANAGE_X`, `PERMISSION_SHOW/CREATE/UPDATE/DELETE_X` | `Permission::new(section, Ability::…).name()` |
| `appendGeneralPermissions()` lists | `Permission::satisfied_by()`: MANAGE always counts; Show is also satisfied by Update or Delete |
| `permission:A\|B\|C` middleware per action | `ensure_permission(Permission)` via `middleware_for` in `src/routes/api.rs` |
| spatie `roles` / `role_has_permissions` / `model_has_roles` | `roles` / `role_permissions` / `role_user` (`database/migrations/2026_12_02_000003_*`) |
| `RoleCode::SuperAdmin` + `UpdateRolesCommand` | `RoleCode::SuperAdmin`: a `SUPER_ADMIN` role grants every permission in code, so a new permission needs no sync |
| `PermissionType::getAllPermissions()` | `Permission::all()` |
| 403 "User does not have the right permissions." | 403 `You do not have permission to do this.` (translated) |

How a request is checked (`src/http/middleware/admin_api.rs`):

1. `ensure_admin_user`: the token's user must have `is_admin` and `active` (403 otherwise).
2. `ensure_permission(p)`: `user.can(AdminPolicy::access, &p)` (authorization.md "Checking
   abilities"). `AdminPolicy` (`src/policies/admin.rs`) has a `before` that refuses non-admins,
   and an async `access` ability that asks `actions::admin_auth::has_permission`: does any role
   of the user list one of `p.satisfied_by()`, or is one of the roles `SUPER_ADMIN`?

## Giving someone permissions

There is no admin UI or API for roles yet (AromaCare has `AdminRoleController`). Rows, for now:

```sql
INSERT INTO roles (code, name, created_at, updated_at) VALUES ('EDITOR', 'Editor', datetime('now'), datetime('now'));
INSERT INTO role_permissions (role_id, permission) VALUES (<role id>, 'PERMISSION_SHOW_EXAMPLE');
INSERT INTO role_user (role_id, user_id) VALUES (<role id>, <user id>);
```

or in Rust with `create!(Role { .. })`, `create!(RolePermission { .. })` and
`user.roles().attach(&role)` (see `admin_with` in `src/testing.rs`). The user must also be an
active admin (`is_admin = 1`, `active = 1`).

## Adding a section

Add a `PermissionSection` variant (and to `PermissionSection::ALL`), use it in the new
resource's `middleware_for` calls and in its docs module (`permissions(..)`). `tests/docs.rs`
fails when docs and route middleware disagree.

## Limits

- No role/permission management endpoints, no per-record (ownership) rules, no caching of the
  permission lookup (two small queries per protected request).
- Permission names are not validated against `Permission::all()` when you insert rows.
