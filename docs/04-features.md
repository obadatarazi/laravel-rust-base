# 04 · Features: enabling and disabling

There is no plugin system or magic discovery for these features. A feature is on when its module
is declared and its routes or calls exist. To turn one off, remove the call sites first, then the
module and its `mod` line. `cargo build` tells you about anything left over.

Laravel itself discovers `#[singleton]`, `#[listener]`, commands, and config sections in any
declared module, so a declared module with those attributes is active without registration.

| Feature | Lives in | Turn off | README |
| --- | --- | --- | --- |
| Health `/up` | `src/app.rs` `.health("/up")` | remove the call | `features/health` |
| Ping | `routes/api.rs`, `handlers/api/ping.rs` | remove route + module | `features/health` |
| Admin API | `routes/api.rs` `/admin` group, `middleware/admin_api.rs` | remove the group; or keep `ADMIN_API_ENABLED=false` (kill switch) | `features/admin_api` |
| Website API | `routes/api.rs` `website()` | remove calls | `features/website_api` |
| Permissions (enforced) | `constant/permission_type.rs`, `constant/role_code.rs`, `ensure_permission`, `policies/admin.rs`, roles tables | remove `.middleware_for(...)` calls (then any active admin may do everything) | `features/permissions` |
| Query filters | `http/query_filter/` | handlers take no `Query<…>` | `features/query_filters` |
| Serialized groups | `constant/serialized_group.rs`, resources | use one shape | `features/serialized_groups` |
| Error format | `src/exceptions/`, `with_errors` in `app.rs` | delete the `with_errors` call to get Laravel's default `{message}` | `features/error_format` |
| CSV export | `api_base/csv.rs`, `*_exports.rs`, export route | remove route + module | `features/csv_export` |
| Email factories | `contracts/`, `factories/email/`, `mail/`, `actions/email.rs` | leave `ADMIN_NOTIFICATION_EMAIL` empty, or remove the call in `actions::examples::create` | `features/email_factories` |
| OpenAPI / Swagger | `src/http/docs/`, `/openapi.json` + `/docs` in `routes/web.rs`, `console/openapi_generate.rs` | remove the two routes (see README) | `features/openapi` |
| Uploads | `actions/uploads.rs`, example `image` / `image_path` | remove calls + `image` fields, then the module | `features/uploads` |
| Translations | included (`en`, `ar`) | always on for `/api`; languages in `src/i18n/mod.rs` | `features/translations` |
| Admin auth | bearer tokens: `http/guards.rs`, `actions/admin_auth.rs`, `handlers/api/admin/auth.rs`, `console/admin.rs`; web pages keep the scaffold session guard | see the README (removing it leaves the admin API open: remove that too) | `features/auth` |

## Adding a new feature module

1. Create `src/<feature>/mod.rs` (or a file).
2. Add `pub mod <feature>;` to `src/lib.rs` (`pub` if tests use it).
3. Register routes in `src/routes/*.rs` or middleware/errors in `src/app.rs` if it needs them.
4. Write `features/<feature>/README.md` saying what it does and how to remove it.
