# openapi (Swagger) — Included, built by a private library

**AromaCare:** L5-Swagger. `#[OA\Get(...)]` attributes on every controller method, the dynamic
`ApiController` (`baseIndex`, `baseStore`, …), `Docs/Schemas`, `Parameters.php`,
`php artisan l5-swagger:generate`, UI at `/api/documentation`, a Bearer auth scheme.

**Base:**

| URL / command | What |
| --- | --- |
| `GET /docs` | Swagger UI (vendored `swagger-ui-dist` 5.36.0, no CDN). Try it out is on. Filters: Options tag, or a GET list → Parameters. HEAD is omitted from the UI; the app still answers it. |
| `GET /openapi.json` | OpenAPI 3.1, rebuilt on every request |
| `laravel openapi:generate` | Writes the same document to `docs/openapi.json` (`--output <path>`, `--check` for CI) |

**Hard rule:** never hand-write or hand-edit `docs/openapi.json`. `/docs` loads the generated
`/openapi.json` (no parallel handwritten Swagger UI definitions). The generator does **not**
scan every Rust file; you must register a module in `modules()` and a `FilterCatalog` in
`catalogs()`. Registration is not handwriting the document. The document itself is 100%
generated. After route or filter changes, run `laravel openapi:generate`.
`--check` (and `scripts/check.sh`) fails if the file is stale or was edited by hand.

Not browser-tested here: `/docs` returns the page and its assets (200) in tests and curl.

## The pieces

```
crates/api_openapi/            PRIVATE path crate (publish = false), depends only on serde_json
├── src/lib.rs                 Kind, Param, Schema, Property, Group, Body, Field, Method (all 8),
│                              Area, PermissionDoc, Success, Operation, Module
├── src/resource.rs            Resource + Side + Action: one declaration → every route's operation
└── src/generate.rs            Api: modules + app envelopes + app errors → OpenAPI JSON

src/http/docs/                 app side (only what the app knows)
├── openapi.rs                 Api config: title, envelopes, HEAD omitted from the spec, forms, admin note, modules()
├── errors.rs                  the error responses /api really returns, and which operation gets which
├── parameters.rs              shared params (page, limit, direction, search, x-locale), sort()
├── schemas/                   resource schemas + request bodies
└── mod.rs                     permission(Permission) → PermissionDoc (enforced: true)

src/http/handlers/api/openapi/ API docs next to the API
├── mod.rs                     modules(): the registry (system, options, admin_auth, permissions, roles, users, examples)
├── system.rs                  Module: /api/ping, /api/version, /api/locales
├── options.rs                 Options catalogs
├── admin_auth.rs, permissions.rs, roles.rs, users.rs
└── examples.rs                Resource("examples") + custom ops (slug, bulk-delete, export)
```

Why a path crate and not a workspace: a path dependency needs no change to how Laravel builds the
app. The crate has its own empty `[workspace]`, so the app stays a single package. Verified with
`laravel dev` (also reloads on crate edits: `package.json` watches `crates/`), `cargo test`,
`laravel route:list`, `laravel openapi:generate`.

## How one declaration expands

```rust
Resource::new("examples", "example")
    .side(Side::website("/api", &WEBSITE_EXAMPLE).actions(&[Action::Index, Action::Show]) …)
    .side(Side::admin("/api/admin", &EXAMPLE).actions(&Action::ALL).store(&STORE).update(&UPDATE)
        .permissions(admin_permission) …)
    .operation(Operation::get("/api/examples/slug/{example}", …))   // escape hatch
```

| Action | Methods documented | Success | Body |
| --- | --- | --- | --- |
| Index | `get` (the app also answers `HEAD`, not listed in the spec) | 200 page envelope (List) | – |
| Show | `get` (the app also answers `HEAD`, not listed in the spec) | 200 one envelope (Details) | – |
| Store | `post` | 201 one envelope (Details) | JSON + form |
| Update | `put`, `patch` (separate operations, same body) | 200 | JSON + form |
| Destroy | `delete` | 200 deleted record | – |

The library knows all eight OpenAPI methods (`get put post delete options head patch trace`) but
only documents what a declaration says. `head` is added for every `get` because the routing guide
says "A `GET` route also responds to `HEAD`" and `route:list` shows `GET|HEAD`. No `options` or
`trace` operations: they aren't routes here. (The server answers `OPTIONS` on any path with
200 + `Allow` by itself and `TRACE` with 405; the spec description says so.)

## Requests documented

| Where | What | Checked by |
| --- | --- | --- |
| path | `{example}` (id), `{example}` (slug on `/slug/`) | path-param count test |
| query | From the resource `FilterCatalog` (Options API): `page`, `limit`, `sort`, `direction`, `search`, `publish` (admin + export only). Not `page`/`limit` on export, not `publish` on the website list. | `documented_query_parameters_match_the_filter`, `documented_query_parameters_match_the_options_catalog`, `tests/options.rs` |
| header | `x-locale` on **every** operation (`Api::common_params`); `Content-Language` documented on every response (`Api::common_headers`) | `every_operation_documents_the_language_header_and_content_language` |
| body | Store: `title` required, `description`, `publish`, `translations`. Update: all optional (PUT = PATCH). Bulk: `ids` | `bodies_are_documented_on_the_write_operations`, live `documented_body_fields_are_the_ones_the_api_reads` |
| media types | JSON for all; `application/x-www-form-urlencoded` for store/update (verified live). Bulk is JSON only in the spec: forms need `ids[]=…`, which OpenAPI can't describe | live test posts a form |

Unknown fields are ignored (not rejected), and the spec says so. No derive macro: the field lists
are declared once per struct and the tests compare them with the real structs and responses.

## Errors documented (all observed on the running app)

| Status | Body | When (rule in `src/http/docs/errors.rs`) |
| --- | --- | --- |
| 400 | `{"success":false,"error":"Bad Request"}` | operations with a body (malformed JSON) |
| 401 | `{"success":false,"error":"Unauthenticated."}` | operations with `security` (no/bad/expired bearer token) |
| 401 | `{"success":false,"error":"These credentials do not match our records."}` | login (`InvalidCredentials`) |
| 403 | `{"success":false,"error":"You do not have permission to do this."}` | admin operations; the description lists the other 403 bodies (not an admin, inactive, `Forbidden` when `ADMIN_API_ENABLED` is off) |
| 404 | `{"success":false,"error":"Not Found"}` | paths with a route key (also any unknown `/api` path) |
| 405 | `{"success":false,"error":"Method Not Allowed"}` + `Allow` | component only (any unrouted method on a known path) |
| 413 | `{"success":false,"error":"Payload Too Large"}` | operations with a body (over 2 MB) |
| 422 | `{"success":false,"error":"…","errors":{field:[…]}}` | operations with a body |
| 429 | `{"success":false,"error":"Too Many Requests"}` + `Retry-After` | login (failed-login throttle) |
| 500 | `{"success":false,"error":"Server Error"}` | every operation |

The English bodies above are what the spec shows. With `x-locale: ar` (or `Accept-Language: ar`)
the same statuses answer in Arabic (`العنصر غير موجود`, `غير مصرح`, translated 422 messages);
`tests/i18n.rs` checks those.

`documented_errors_match_the_renderer_*` triggers each one (except 500: there is no failing route)
and compares the exact body. Not documented because not returned: 400 for query strings (every
filter field is lenient), 415 (a non-JSON body is read as empty and fails validation with 422),
429 outside login (no other rate limit).

## Auth in the spec

`components.securitySchemes.bearerAuth` (`type: http`, `scheme: bearer`) is documented because
the app really checks it (`Authenticate::via::<AdminTokens>()`), and every operation that runs
that guard has `security: [{bearerAuth: []}]` (`Operation::authenticated`, set by
`Operation::admin`; login opts out with `.public()`). `tests/docs.rs` compares this with the
route middleware. Admin operations carry `x-permission: {name, satisfiedBy, enforced: true}`.
In Swagger UI: run **Auth → Log in**, click **Authorize**, paste `data.token`.

`/docs` and `/openapi.json` themselves are not behind a login (Laravel for Rust documents no
way to protect a `route.view` without your own middleware, and a browser can't send a bearer
token to open a page). **Don't expose them publicly**: they are gated outside `local`/`testing` (`DOCS_ENABLED` + `DOCS_TOKEN`, `/docs/unlock` or `x-docs-token`). Still prefer leaving them disabled or blocking them at the
proxy on servers.

## Adding a resource's docs

Do not edit `docs/openapi.json` by hand at any step.

1. `FilterCatalog` on the filter, registered in `catalogs()`, plus options routes.
2. Schemas and bodies in `src/http/docs/schemas/<thing>.rs`.
3. `src/http/handlers/api/openapi/<things>.rs`: one `Resource` declaration (copy `examples.rs`).
   List/export query parameters come from `parameters::query_params` on that catalog.
4. `mod <things>;` + `<things>::module()` in `modules()`. The generator will not pick the module
   up until it is registered.
5. `laravel openapi:generate` (the only way `docs/openapi.json` is updated). Don't add
   `x-locale` yourself: every operation gets it.
6. `cargo test` (fails if a route/method has no docs, a doc has no route, admin docs and middleware
   disagree, or the file is stale). Add the filter/sort/schema lines to `tests/docs.rs`.

## Why not … ?

- **Framework OpenAPI**: none in Laravel for Rust 0.1.4.
- **utoipa / utoipa-axum / utoipa-swagger-ui**: would mean merging Axum routers into Laravel's
  router (undocumented). Not used.
- **Reading the route table in code**: private `laravel-rust-core`. Tests use `route:list --json`.
- **`route.openapi()`**: doesn't exist; not invented.
- **A proc-macro derive on the request structs**: they already carry `#[laravel::input]` /
  `#[laravel::query]`, which rewrite them; stacking a home-made derive on top would depend on
  those macros' output. Explicit field lists + drift tests are honest and robust.

## Remove

Delete the `/openapi.json` and `/docs` routes in `src/routes/web.rs`, `src/http/handlers/openapi.rs`,
`src/http/handlers/api/openapi/`, `src/console/openapi_generate.rs`, `src/http/docs/`,
`resources/views/docs.html`, `public/js/swagger-init.js`, `public/vendor/swagger-ui/`,
`docs/openapi.json`, `tests/docs.rs`, `crates/api_openapi` and its line in `Cargo.toml`.
