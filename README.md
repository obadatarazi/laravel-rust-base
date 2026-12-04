<p align="center">
  <img src="docs/images/laravel-rust-base-banner.jpg" alt="Laravel Rust Base — a Laravel for Rust API starter" width="100%">
</p>

# Laravel Rust Base

**Public starter** for new APIs on **Laravel for Rust** (`laravel-rust` 0.1.4, beta). Use the
GitHub **Use this template** button, or clone and rename. MIT licensed.

It keeps the layer structure and the reusable "engine" of the AromaCare Laravel PHP backend
(thin controllers, FormRequests, query filters, services, List/Details resources, the
`{success, data}` envelope, admin vs website API, permission prefixes, docs schemas), expressed
the way Laravel for Rust expects.

| For you | Not for you (yet) |
| --- | --- |
| Learning / shipping a new Laravel-for-Rust API with a known pattern | Dropping this binary onto a public server as-is |
| Copying the `examples` resource end to end | Treating admin auth as audited / production-hardened |
| Generated OpenAPI, `en`/`ar`, admin permissions, uploads on `public` disk | Image processing / private-disk temporary URLs (not included) |

It contains **no AromaCare product code**. One example resource, `examples`, runs through every
layer so you can see the pattern working and copy it. It speaks **English and Arabic**: send
`x-locale: ar` (AromaCare's header) and errors, validation messages, and translated content come
back in Arabic. See [Languages](#languages-x-locale).

> The admin API has real bearer-token login and enforced AromaCare-style permissions
> ([Admin login](#admin-login-and-permissions)), and is still closed unless
> `ADMIN_API_ENABLED=true`. It is a tested foundation, not an audited product: read the limits in
> [features/auth](features/auth/README.md) and
> [docs/09-local-run-and-deploy-notes.md](docs/09-local-run-and-deploy-notes.md) before deploying.
> Never deploy with `APP_DEBUG=true` or with `/docs` public.

## If you just got this repo

What you need, from the [Laravel for Rust installation guide](https://laravel.com/rust/docs/installation):

- **Rust 1.99 or later.** This crate's `Cargo.toml` asks for 1.99. Install with [rustup](https://rustup.rs):
  `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Node.js.** `package.json` asks for `^22.18.0 || ^24.11.0 || >=26.0.0`. Needed for `laravel dev` and the welcome page, not for the API or Swagger.
- **Git.**
- **Laravel CLI.** On macOS and Linux: `curl -fsSL https://laravel.com/install.sh | sh`. On Windows PowerShell: `powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"`. Open a new terminal, then check that `laravel --version` starts with `Laravel CLI`.

Then, from the project folder:

```sh
cp .env.example .env
npm install
laravel install            # APP_KEY, migrate, first admin email/password (no admin seeder)
laravel db:seed examples   # optional: two published demo examples, English + Arabic
laravel dev
```

`laravel install` asks to generate `APP_KEY` when it is empty, runs migrations, can turn on
`ADMIN_API_ENABLED`, then prompts for the first super admin (email, name, password). Nothing is
seeded with a password. Prefer this on a fresh clone over running `key:generate`, `migrate`, and
`admin:create` by hand.

Already had an older copy? Run `laravel migrate` again after pulling: new migrations (such as
`example_translations`, roles and tokens) are not applied by themselves.

To add another admin later (or if you skipped the install prompt):

```sh
laravel admin:create --email you@example.com --name "Your Name"
```

The app is at [http://127.0.0.1:8000](http://127.0.0.1:8000). SQLite is the default
(`storage/app/database.sqlite` is created on migrate and is gitignored). You do not need
PostgreSQL. Session, cache, and queue in `.env.example` use the database, not Redis.

API and Swagger only, without Vite (handy if port 8000 is already taken):

```sh
SERVER_PORT=8010 cargo run
```

Then open [http://127.0.0.1:8010/docs](http://127.0.0.1:8010/docs).

`.env` is gitignored on purpose. Never commit it. Never put a real password in `.env.example`,
a seeder, or the README; the first admin comes from `laravel install` (or later
`laravel admin:create`).

## Filters and the Options API

List and export filters (`page`, `limit`, `sort`, `direction`, `search`, and admin `publish`)
are not a guess: their names and types come from a catalog next to the query filter. Call:

| Endpoint | Who | What you get |
| --- | --- | --- |
| `GET /api/options` | Public | The catalog URLs for every resource |
| `GET /api/options/examples` | Public | Website filters and types for examples |
| `GET /api/admin/options/examples` | Admin (token + show permission) | The same, plus `publish` and the export path |

Each filter has `type` (`string`, `integer`, `boolean`, `enum`), `in` (`query` or, for
`x-locale`, `header`), allowed `values`, defaults, and `usedOn` (`list` and/or `export`).
`search` also lists `searchColumns` (including translations). `x-locale` is a **header**, not a
query filter. These paths follow AromaCare's `/api/options/...` Options API (which returns
`{label, value}` for enums and lookups); this starter also returns the filter `type` so a client
can render a form.

Laravel for Rust 0.1.4 does not document an HTTP `QUERY` method (router methods are get, post,
put, patch, delete, options). Use GET list/export plus this Options API.

## Generated Swagger

The spec is **not** a file someone has to keep in sync by hand. The app builds it from the API
modules whenever you ask for it. Query parameters on list/export are generated from the same
filter catalog as the Options API; `scripts/check.sh` and the docs tests fail if they drift.

| What | Where |
| --- | --- |
| Swagger UI | [http://127.0.0.1:8000/docs](http://127.0.0.1:8000/docs). Uses only the files in `public/vendor/swagger-ui/` (no CDN, works offline). |
| Live spec | [http://127.0.0.1:8000/openapi.json](http://127.0.0.1:8000/openapi.json). Rebuilt on every request from `src/http/handlers/api/openapi`. |
| Committed copy | `docs/openapi.json`. Same document, for review, clients, and CI. |
| Regenerate the file | `laravel openapi:generate`. `--check` exits 1 if the file is out of date. |

Open [http://127.0.0.1:8000/docs](http://127.0.0.1:8000/docs). **Try it out** is on. To find the
filters: open the **Options** tag and run `GET /api/options/examples`, or open a GET list/export
operation and use the **Parameters** section. The search box at the top of the page only filters
the operation list. `x-locale` is a header on every operation (`en` / `ar`). Every `GET` also
answers `HEAD` in the running app (headers only), but `HEAD` is left out of the spec so the UI
stays readable.

- Website routes (`/api/ping`, `/api/locales`, `/api/options`, `/api/examples`, …) work with the default `.env`. After a fresh migrate the `examples` table is empty, so the list is `[]` until you run `laravel db:seed examples` or create a **published** row.
- Admin routes (`/api/admin/...`) return **403** until `.env` has `ADMIN_API_ENABLED=true` and you restart. Then: run **Admin: Auth → Log in**. If `data.twoFactorRequired` is true, finish with **Complete 2FA challenge**, then copy `data.token`. Click **Authorize** (top right), paste the token (without `Bearer`). Use `data.refreshToken` with **Refresh tokens** when the access token expires. This browser can remember the Authorize value. Without a token they answer 401; without the permission shown on the operation (`x-permission`), 403.
- Create a published example (admin switch on, logged in), then the website list and slug route will show it:

```sh
TOKEN=$(curl -s -X POST http://127.0.0.1:8000/api/admin/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"you@example.com","password":"<your password>"}' | jq -r .data.token)
curl -s -X POST http://127.0.0.1:8000/api/admin/examples \
  -H "authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"title":"First Example","description":"Some text","publish":true}'
curl -s http://127.0.0.1:8000/api/examples
curl -s http://127.0.0.1:8000/api/examples/slug/first-example
```

When you add a resource, add a `FilterCatalog` next to its query filter (and register it in
`catalogs()`), declare a `Resource` in `src/http/handlers/api/openapi/<things>.rs` using
`parameters::query_params` from that catalog, add `GET /api/options/<things>` (and the admin
twin), and add the module to `modules()`. The library (`crates/api_openapi`) expands routes,
query parameters, bodies, and errors; tests fail if the Options API, the OpenAPI parameters,
and the filter struct drift. Step-by-step:
[docs/03-adding-a-resource.md](docs/03-adding-a-resource.md),
[features/openapi/README.md](features/openapi/README.md),
[crates/api_openapi/README.md](crates/api_openapi/README.md).

Do not put `/docs` or `/openapi.json` on a public server. They list every admin route. In
`local` and `testing` they are open when `DOCS_TOKEN` is unset (the friend path). Elsewhere they
stay off unless `DOCS_ENABLED=true` and `DOCS_TOKEN` is set; then open `/docs/unlock` or send
`x-docs-token`. Swagger's Authorize button does not protect these pages.

## Admin login and permissions

AromaCare's `auth:api` + spatie permissions, rebuilt from documented Laravel for Rust APIs
(details and doc references: [features/auth](features/auth/README.md),
[features/permissions](features/permissions/README.md)):

- `POST /api/admin/auth/login` (email + password of an active admin) → a short-lived access token
  (`ADMIN_ACCESS_TOKEN_TTL_MINUTES`, default 15) plus a refresh token (default 14 days). If 2FA is
  enabled, the first step returns a challenge instead of usable tokens. Wrong credentials: 401.
  Not an admin / inactive: 403. 5 failed tries per email + IP per minute, then 429 (needs a working
  `CACHE_STORE`, typically `database`).
- `POST /api/admin/auth/refresh` rotates the refresh token. Reuse of a replaced or revoked refresh
  token revokes that family. `POST /api/admin/auth/logout` revokes this session;
  `POST /api/admin/auth/logout-everywhere` and a successful change-password or password-reset
  revoke every session.
- Password reset: `POST /api/admin/auth/password/forgot` (same response whether or not the email
  exists) and `POST /api/admin/auth/password/reset`. Mail is queued; with `MAIL_MAILER=log` the
  reset URL is in the log, not in the API body. Production needs a real mailer and `APP_URL`.
- Optional TOTP 2FA: setup returns a secret and `otpauth://` URI (add it in an authenticator app;
  there is no QR endpoint), then confirm. Login requires a TOTP or unused recovery code.
- Authorized admins can create other admins (`POST /api/admin/users`) and manage roles
  (`/api/admin/roles`). `SUPER_ADMIN` and other protected roles cannot be deleted or stripped of
  their meaning. `laravel admin:create` still works (hidden 12+ character password, twice). There
  is no public self-registration.
- Every other `/api/admin/*` call needs `Authorization: Bearer <token>` (401 `Unauthenticated.`
  without), an active admin, and the action's permission through one of the user's roles; a
  `SUPER_ADMIN` role has all. Otherwise 403. Permissions are cached briefly and invalidated when
  roles change.
- `ADMIN_API_ENABLED=false` (the `.env.example` default) still closes the whole admin API with
  403, as a kill switch on top of the checks (login and the new endpoints included).
- Auth messages follow `x-locale` (`x-locale: ar` → `غير مسجل الدخول.`).
- HTTPS is the reverse proxy's job, not this app's. This is a tested foundation, not an audited
  security product; see [features/auth](features/auth/README.md) “Limits”.

## Languages (x-locale)

The API speaks `en` (default) and `ar`. The language of a request is, first match:

1. the `x-locale` header, as in AromaCare: `x-locale: ar`;
2. the `Accept-Language` header (highest `q` wins), such as `ar-SY,ar;q=0.9,en;q=0.8`;
3. `en`.

Unsupported values (`x-locale: fr`) are ignored. A region counts as its language (`ar-SY` is
`ar`). Every `/api` response says which language it used in `Content-Language`. There is no
`?locale=` query parameter (AromaCare doesn't have one either).

What changes with the language:

| What | `x-locale: en` (or nothing) | `x-locale: ar` |
| --- | --- | --- |
| Errors on any `/api` URL | `{"success":false,"error":"Not Found"}` | `{"success":false,"error":"العنصر غير موجود"}` |
| Validation (422) | `The title field is required.` | `حقل العنوان مطلوب.` |
| Website examples (`/api/examples...`) | English `title` / `description`, `"locale":"en"` | the Arabic translation when there is one, else English, and `"locale"` says which |
| Admin examples | English columns + every translation under `translations` | the same (admins edit all languages); only messages change |
| `GET /api/locales` | `current: "en"` | `current: "ar"`, plus every language's name and text direction |

Try it (with `laravel db:seed examples` done):

```sh
curl -s http://127.0.0.1:8000/api/examples -H 'x-locale: ar'
curl -s http://127.0.0.1:8000/api/examples/999 -H 'x-locale: ar'
curl -s http://127.0.0.1:8000/api/locales -H 'accept-language: ar'
```

Writing translations (admin switch on). The English text is the example's own `title` /
`description`; other languages go under `translations`:

```sh
curl -s -X POST http://127.0.0.1:8000/api/admin/examples \
  -H 'content-type: application/json' \
  -d '{"title":"Hello","publish":true,"translations":{"ar":{"title":"مرحبا","description":"نص"}}}'
# Update: a sent language replaces it, "ar": null removes it, languages left out stay.
curl -s -X PATCH http://127.0.0.1:8000/api/admin/examples/1 \
  -H 'content-type: application/json' -d '{"translations":{"ar":{"title":"أهلاً"}}}'
```

Strings live in `lang/en.json` and `lang/ar.json`; `cargo test` fails if a key or a `:placeholder`
is missing from one of them. To add a language, or to make your own resource translated, read
[features/translations/README.md](features/translations/README.md). Laravel for Rust 0.1.x has
no translator of its own, so this is the app's own small one built on documented pieces; the
README lists what it does not do.

## What you get

| Endpoint | What it shows |
| --- | --- |
| `GET /` | The scaffold's welcome page (Inertia + React) |
| `GET /up` | Health check (200) |
| `GET /api/ping` | Success envelope |
| `GET /api/locales` | Supported languages and the one this request got (`x-locale`) |
| `GET /api/options` | Catalog URLs for every resource's filters |
| `GET /api/options/examples` | Website filter names, types, values, defaults |
| `GET /api/admin/options/examples` | Admin filter catalog (includes `publish`) |
| `GET /api/version` | Scaffold route, unchanged shape |
| `GET /api/examples` | Website list: published only, filters, sort, pagination envelope, in the `x-locale` language |
| `GET /api/examples/{example}` | Website details (404 for drafts), in the `x-locale` language |
| `GET /api/examples/slug/{slug}` | Website details by slug |
| `GET/POST /api/admin/examples` | Admin list / create (201), with `translations` |
| `GET/PUT/PATCH/DELETE /api/admin/examples/{example}` | Admin show / update / delete |
| `POST /api/admin/examples/bulk-delete` | Bulk delete with `deletedIds` / `notFoundIds` |
| `GET /api/admin/examples/export` | CSV export of the filtered list |
| `GET /docs` | Swagger UI (vendored, no CDN) for the spec below |
| `HEAD` on every GET route | The app answers it (headers only); omitted from Swagger UI |
| `GET /openapi.json` | OpenAPI 3.1, built live from `src/http/handlers/api/openapi` |

## Start a new project from this base

Preferred: on GitHub, click **Use this template** → create your repo, then clone it.

Or locally:

```sh
gh repo clone obadatarazi/laravel-rust-base my-new-api
cd my-new-api
rm -rf .git target && git init
```

Then:

1. In `Cargo.toml`, change `[package] name` (keep `[lib] name = "app"`).
2. `cp .env.example .env`, set `APP_NAME`, and generate a key if `APP_KEY` is empty
   (`laravel key:generate`).
3. `npm install` (the welcome page and Vite need it).
4. `laravel migrate`
5. `scripts/check.sh` (format, clippy, every test, spec up to date; the same as CI)
6. Rename or delete the `examples` resource once you have your first real one
   ([docs/03-adding-a-resource.md](docs/03-adding-a-resource.md) lists every file).
7. Change the languages if you need others: `src/i18n/mod.rs` + `lang/<code>.json`
   ([features/translations/README.md](features/translations/README.md)).

## Checks before you push

```sh
scripts/check.sh
```

It runs what `.github/workflows/ci.yml` runs: `cargo fmt --check`, clippy with `-D warnings`
(app and `crates/api_openapi`), the crate's tests, `cargo test` (API, OpenAPI vs
`laravel route:list`, i18n, examples), and `laravel openapi:generate --check`. CI needs no
secrets, no `.env`, no Postgres, and no Redis.

## Add a resource (checklist)

Full version with code: [docs/03-adding-a-resource.md](docs/03-adding-a-resource.md).

1. Migration: `database/migrations/<date>_create_things_table.rs` (+ `<date>_create_thing_translations_table.rs` if its text is translated)
2. Model + factory: `src/models/thing.rs` (+ `thing_translation.rs` and a `#[has_many] translations`), export in `src/models/mod.rs`
3. Filter: `src/http/query_filter/thing_filter.rs`, export in its `mod.rs`
4. Requests: `src/http/requests/admin/thing_request.rs` (Store + Update), export. Use
   `validation.*` keys as rule messages (`required.message("validation.required")`) so 422s
   follow `x-locale`; add any new key to **both** `lang/en.json` and `lang/ar.json`, and field
   names under `attributes`
5. Resources: `src/http/resources/thing_resource.rs` and `resources/website/thing_resource.rs`
   (the website one reads `i18n::current()` for translated text)
6. Actions: `src/actions/things.rs`, declare in `src/actions/mod.rs`
7. Handlers: `src/http/handlers/api/things.rs` and `api/admin/things.rs` (+ exports/bulk modules)
8. Permission: add `PermissionSection::Thing` in `src/constant/permission_type.rs`
9. Routes: register in `website()` and `admin::routes` in `src/routes/api.rs`
10. Docs (Swagger, from the private `crates/api_openapi` library): schemas + bodies in
    `src/http/docs/schemas/thing.rs`; one `Resource` declaration in
    `src/http/handlers/api/openapi/things.rs` (website/admin sides + custom routes); add
    `mod things;` and `things::module()` to `modules()` in that folder's `mod.rs`; run
    `laravel openapi:generate`. Don't list `x-locale`: every operation gets it automatically
11. Tests: `tests/things.rs` (copy the language cases from `tests/i18n.rs`); run
    `scripts/check.sh` (it fails if a route has no docs, `docs/openapi.json` is stale, or a
    `lang` key is missing) and `laravel route:list`

## Documentation

| File | Topic |
| --- | --- |
| [docs/00-overview.md](docs/00-overview.md) | What this is and the main ideas |
| [docs/01-structure.md](docs/01-structure.md) | Folder tree and AromaCare path → this path |
| [docs/02-request-flow.md](docs/02-request-flow.md) | A request from route to JSON |
| [docs/03-adding-a-resource.md](docs/03-adding-a-resource.md) | Every file for a new resource |
| [docs/04-features.md](docs/04-features.md) | Turning features on and off |
| [docs/05-api-json.md](docs/05-api-json.md) | Exact success and error shapes |
| [docs/06-aromacare-map.md](docs/06-aromacare-map.md) | Class-by-class AromaCare map |
| [docs/07-conventions.md](docs/07-conventions.md) | Naming and API conventions |
| [docs/08-testing.md](docs/08-testing.md) | Tests |
| [docs/09-local-run-and-deploy-notes.md](docs/09-local-run-and-deploy-notes.md) | Running locally, deploy notes |
| [features/openapi](features/openapi/README.md) | Swagger / OpenAPI: how the spec is built |
| [features/translations](features/translations/README.md) | Languages: `x-locale`, `lang/*.json`, translated models, limits |
| [features/](features/) | One README per optional area: what is in, what is not |

Framework docs for the installed version: run
`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`, or read
<https://laravel.com/rust/docs/>.
