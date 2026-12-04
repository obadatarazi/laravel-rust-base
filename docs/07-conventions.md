# 07 · Conventions

## Naming

| Thing | Rule | Example |
| --- | --- | --- |
| Table | snake_case plural | `examples`, `blog_posts` |
| Model | singular PascalCase, one file | `src/models/example.rs` → `Example` |
| Columns / Rust fields | snake_case | `created_at` |
| JSON keys out | camelCase (`#[serde(rename_all = "camelCase")]`) | `createdAt`, `totalItems` |
| JSON keys in | camelCase accepted on request structs | `{"publish": true}` |
| Handler module | plural resource name | `handlers/api/examples.rs` |
| Admin handler module | same name, under `admin/` | `handlers/api/admin/examples.rs` |
| Non-CRUD operation | its own module named after the noun | `example_exports.rs`, `example_bulk_deletes.rs` |
| Handler functions | `index`, `show`, `store`, `update`, `destroy` | |
| Actions module | plural, functions named by verb | `actions::examples::create` |
| Request structs | `Store<Thing>Request`, `Update<Thing>Request` | |
| Filter | `<Thing>Filter`, sort enum `<Thing>Sort` | |
| Resource | `<Thing>Resource` (admin), `website::<Thing>Resource` | |
| Permission | `PermissionSection::<Thing>`, code `UPPER_SNAKE` | `PERMISSION_CREATE_EXAMPLE` |
| Docs schema const | `UPPER_SNAKE` | `schemas::EXAMPLE` |

## Layers

- Handlers: input → one action → envelope. No queries in handlers.
- Actions: queries, writes, side effects. No HTTP types except the validated input structs.
- Resources: the only place that decides JSON shape. Never return a model directly from the API.
- Admin and website resources are separate types even when similar; website ones never expose
  admin-only fields (`publish`).

## List vs Details

- List (index): what a table row needs. Small.
- Details (show, store, update, destroy): everything the edit page needs.
- Implement with `Option` fields + `#[serde(skip_serializing_if = "Option::is_none")]`.

## Paging

- `?page=` (1-based) and `?limit=` (default 10, max 200, larger values served at 200).
- Always end ordering with a unique column (`id`), so pages are stable.

## Sorting

- `?sort=<column>&direction=asc|desc`. Only the columns in the filter's sort enum are accepted.
  Unknown values are ignored.

## Permissions

- One `PermissionSection` per admin resource; codes follow AromaCare:
  `MANAGE_X`, `PERMISSION_SHOW_X`, `PERMISSION_CREATE_X`, `PERMISSION_UPDATE_X`, `PERMISSION_DELETE_X`.
- Attach with `middleware_for` on the resource and `.middleware(...)` on extra routes.

## Rust style

From the project's `AGENTS.md` and Laravel's skill: short functions, early returns, no
speculative abstraction, comments only for a non-obvious *why*, `laravel::now()` for time,
`use laravel::prelude::*` in handlers, `Valid<T>` last.
