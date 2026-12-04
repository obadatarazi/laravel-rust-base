# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`); everything CI runs: `scripts/check.sh`
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `laravel-rust-base-patterns` — This starter's AromaCare-style layers, how to add a resource, generated-only OpenAPI, auth, and i18n. Load it before adding or changing an API resource, route, filter, or OpenAPI module.

## Base project patterns

This app is a reusable starter modelled on the AromaCare Laravel (PHP) backend structure (layers
and patterns only, not the AromaCare product domain). Treat it as Laravel conventions in Rust —
not PHP Laravel, and not a bare Axum app. Use only official Laravel Rust 0.1.4 docs. Do not use
private `laravel-rust-core` internals, and do not invent framework APIs.

Before changing code, read:

- `docs/01-structure.md` — where things live and the AromaCare → Rust path map.
- `docs/03-adding-a-resource.md` — the exact files to copy for a new resource.
- `docs/05-api-json.md` — the JSON envelope and error format; keep every API response in it.
- `docs/07-conventions.md` — naming and layering rules.
- `features/*/README.md`, especially `features/auth`, `features/openapi`, and
  `features/translations`.
- `.agents/skills/laravel-rust-base-patterns/SKILL.md` — this app's workflow, in skill form.

Rules for this base:

- Handlers stay thin: validated input → a function in `src/actions/<things>.rs` when there is
  domain work, then `api_base::ok`, `created`, or `paginated`. List and export handlers apply a
  `FilterCatalog`; do not grow business rules in the handler.
- Every API response goes through a resource type (`src/http/resources`) and a `SerializedGroup`.
- Keep the JSON envelopes: one record `{success, message, data}`; lists
  `{success, statusCode, pagination}`; errors `{success:false, error}`, plus `errors` for
  validation.
- Public under `/api/admin` (still behind the `ADMIN_API_ENABLED` kill switch, which closes every
  admin route including login): login, refresh, password forgot/reset, and the 2FA login
  challenge. Every other `/api/admin/*` route lives in the `signed_in` group in
  `src/routes/api.rs` (bearer token + `ensure_admin_user`), each with a per-action
  `ensure_permission(...)`.
- OpenAPI / Swagger is generated only. Never hand-write or hand-edit `docs/openapi.json`, and do
  not add a parallel handwritten Swagger definition. `/docs` loads generated `/openapi.json`.
  When you add or change an API route or its filters: put a `FilterCatalog` on the query filter,
  register it in `catalogs()`, add `GET /api/options/<things>` and the admin twin when needed,
  declare the module under `src/http/handlers/api/openapi/`, register it in `modules()`, use
  `parameters::query_params` from the catalog, then run `laravel openapi:generate`. The generator
  does not scan every Rust file by itself — you must register the module. The document itself must
  be 100% generator output. Do not invent HTTP `QUERY`, or `OPTIONS`/`TRACE` as app routes. Omit
  `HEAD` from the spec (GET still answers HEAD in the app). Keep `tests/docs.rs` and the
  catalog-drift tests passing. See `features/openapi/README.md`.
- `crates/api_openapi` must stay framework-free (only `serde_json`). Its own tests run with
  `cargo test --manifest-path crates/api_openapi/Cargo.toml`. Only document HTTP methods and
  error statuses the app really returns; `tests/docs.rs` compares with `route:list` and live
  responses.
- Auth is real but not audited (`features/auth/README.md`): opaque bearer access tokens via a
  documented `RequestGuard`, hashed rotatable refresh tokens, TOTP 2FA with recovery codes,
  password forgot/reset, change password, logout, and logout-everywhere. Admin user and role CRUD
  are included; the permissions catalog is list and list-by-section only (no permission
  create/update/delete, like AromaCare), gated by `PERMISSION_LIST`. Creating an admin user is
  authorized only, not public sign-up. `SUPER_ADMIN` and protected roles cannot be deleted or
  have their code changed. The last active super admin cannot be demoted, deactivated, deleted,
  or stripped of `SUPER_ADMIN`. Do not
  call this audited or production-hardened. Never put a real password in the repo or seeders;
  create admins with `laravel install` (first time) or `laravel admin:create`. Tests may use the
  factory password only, and sign in with `.acting_as(&app::testing::super_admin().await?)` or
  `admin_with(&[..])`.
- Languages (`features/translations/README.md`): `/api` follows the `x-locale` header (`en` or
  `ar`), then `Accept-Language`, then `en`. Every user-facing API message comes from
  `lang/en.json` + `lang/ar.json` (add each new key to both; `cargo test` checks). `x-locale` is a
  header, not a query filter — don't list it in an API module: `Api::common_params` adds it to
  every operation. Validation rules use `validation.*` keys as `.message(..)`. Website resources
  read `i18n::current()` for translated text; translated models keep the default language in their
  own columns and others in a `<model>_translations` table.
- Before finishing, run `scripts/check.sh` (fmt, clippy `-D warnings` for the app and the OpenAPI
  crate, tests, and `laravel openapi:generate --check`). Do not commit `.env`, sqlite databases,
  `target/`, or `node_modules`.
