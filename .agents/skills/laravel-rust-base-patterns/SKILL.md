---
name: laravel-rust-base-patterns
description: Follow this starter's AromaCare-style layers, generated-only OpenAPI, auth, and i18n when adding or changing resources in laravel-rust-base. Use before adding a resource, route, filter, or OpenAPI module, or when updating admin users, roles, or permissions.
---

# laravel-rust-base patterns

This is a project skill for this starter, not an official Laravel for Rust scaffold skill. Do not
overwrite the other skills under `.agents/skills/`. Use official Laravel Rust 0.1.4 docs only;
do not invent framework APIs or use private `laravel-rust-core` internals.

Before changing code, read:

- `docs/01-structure.md`
- `docs/03-adding-a-resource.md` (the file-by-file checklist for a new resource)
- `docs/05-api-json.md`
- `docs/07-conventions.md`
- `features/auth/README.md`, `features/openapi/README.md`, and `features/translations/README.md`

Then follow the "Base project patterns" section in `AGENTS.md`. The rules below are the same
ones; if they ever disagree, prefer `AGENTS.md` and the docs listed above.

## Layers

- Handlers stay thin: validated input → a function in `src/actions/<things>.rs` when there is
  domain work, then `api_base::ok`, `created`, or `paginated`. List and export handlers apply a
  `FilterCatalog`; do not grow business rules in the handler.
- Every API response goes through a resource type in `src/http/resources` and a `SerializedGroup`.
- Keep the JSON envelopes: one record `{success, message, data}`; lists
  `{success, statusCode, pagination}`; errors `{success:false, error}`, plus `errors` for
  validation.
- Public under `/api/admin` (still behind the `ADMIN_API_ENABLED` kill switch, which closes every
  admin route including login): login, refresh, password forgot/reset, and the 2FA login
  challenge. Every other `/api/admin/*` route lives in the `signed_in` group in
  `src/routes/api.rs` (bearer token + `ensure_admin_user`), each with per-action
  `ensure_permission(...)`.

## OpenAPI / Swagger (hard rule)

- Never hand-write or hand-edit `docs/openapi.json`, and do not add a parallel handwritten
  Swagger definition. `/docs` loads generated `/openapi.json`.
- When you add or change an API route or its filters: put a `FilterCatalog` on the query filter,
  register it in `catalogs()`, add `GET /api/options/<things>` and the admin twin when needed,
  declare the module under `src/http/handlers/api/openapi/`, register it in `modules()`, use
  `parameters::query_params` from the catalog, then run `laravel openapi:generate`.
- The generator does not scan every Rust file by itself. You must register the module. The
  document itself must be 100% generator output.
- Do not invent HTTP `QUERY`, or `OPTIONS`/`TRACE` as app routes. Omit `HEAD` from the spec (GET
  still answers HEAD in the app).
- Keep `tests/docs.rs` and the catalog-drift tests passing.

## Auth (real, but not audited — never call it production-hardened)

- Opaque bearer access tokens, hashed rotatable refresh tokens, TOTP 2FA with recovery codes,
  password forgot/reset, change password, logout, and logout-everywhere.
- Admin user and role CRUD, plus a permissions catalog that is list and list-by-section only
  (no permission create/update/delete, like AromaCare), gated by `PERMISSION_LIST`. Creating an
  admin user is authorized only, not public sign-up.
- `SUPER_ADMIN` and protected roles cannot be deleted or have their code changed. The last
  active super admin cannot be demoted, deactivated, deleted, or stripped of `SUPER_ADMIN`.
- Never put a real password in the repo or seeders. Create the first admin with
  `laravel install` (or later `laravel admin:create`). Tests may use the factory password only.

## Languages

- `/api` follows the `x-locale` header (`en` or `ar`), then `Accept-Language`, then `en`. Add
  every new user-facing string to both `lang/en.json` and `lang/ar.json`. `x-locale` is a header,
  not a query filter.

## Before finishing

Run `scripts/check.sh` (fmt, clippy `-D warnings` for the app and the OpenAPI crate, tests, and
`laravel openapi:generate --check`). Do not commit `.env`, sqlite databases, `target/`, or
`node_modules`.
