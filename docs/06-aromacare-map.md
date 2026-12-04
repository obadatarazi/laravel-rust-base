# 06 · AromaCare map

What each AromaCare class or idea became, and why.

## The dynamic engine

| AromaCare | Base project | Notes |
| --- | --- | --- |
| `ApiController` (`$service`, `$resource`, `$permissionPrefix`) | `src/http/api_base` + `PermissionSection` + per-action `ensure_permission` | No controller base class in Laravel for Rust. The three properties become: the action module the handler calls, the resource type it passes to `ok`/`paginated`, and the section in the route file. |
| `appendGeneralPermissions()` | `resource!(...).middleware_for([Action::…], ensure_permission(...))` in `src/routes/api.rs` | Same mapping: index/show/export → Show, store → Create, update → Update, destroy/bulk → Delete. `Permission::satisfied_by()` builds the same `MANAGE_X\|PERMISSION_…_X` lists. Enforced: `ensure_permission` → `AdminPolicy::access` → the user's roles (`role_permissions`); `SUPER_ADMIN` grants all. |
| `baseIndex($filter)` | `actions::<things>::find_all_paginated` + `api_base::paginated(page, List)` | |
| `baseIndex($filter, true)` | `find_all_published` (website handlers) | |
| `baseIndexUser($filter, $user)` | not included | Add `find_all_paginated_by_user(filter, &user)` with `.filter(Thing::user_id.eq(user.id))` once auth exists. |
| `baseShow($model)` | route model binding `thing: Thing` + `api_base::ok(Resource::make(&thing, Details))` | |
| `baseStore($request)` → 201 | `Valid<StoreThingRequest>` + `actions::create` + `api_base::created` | |
| `baseUpdate` | `Valid<UpdateThingRequest>` (`Sometimes<T>` fields) + `actions::update` | |
| `baseDestroy` | `actions::delete` + `api_base::ok(resource)` | Returns the deleted record like AromaCare. |
| `baseBulkDestroy($request, $scope)` | `<thing>_bulk_deletes::store` + `actions::bulk_delete(ids)` → `BulkDeleteResult` | `$scope` (keep ids inside a parent) is not included; add a filter on the parent id in the action when you need nested bulk deletes. |
| `baseExport` + `CsvExportService` | `<thing>_exports::show` + `actions::export(filter)` + `api_base::Csv` | Columns are listed in the handler. AromaCare reads them off the schema and resolves relation names; add that per resource. Large tables: switch to `Download::try_stream`. |
| `ApiResponser::successResponse` | `api_base::ok` / `created` | |
| `ApiResponser::successPaginatedResponse` | `api_base::paginated` | Same keys. |
| `ApiResponser::errorResponse` | `ErrorResponse`, rendered by `src/exceptions` | |
| `SerializedGroup` (set on request) | `SerializedGroup` passed to `ApiResource::make` | Explicit argument instead of hidden request state. `Profile` group not included. |
| `JsonResource` + `$this->when(...)` | `ApiResource<M>` + `Option` fields with `skip_serializing_if` | |
| `QueryFilter` base | `trait QueryFilter` (`limit()`, `direction()`), `MAX_PAGE_LIMIT = 200`, default 10 | |
| `XFilter` (`$validationArray`, `$searchColumns`, method per filter) | `#[laravel::query]` struct + `apply()` | Bad filter values are dropped (Laravel's lenient query input) instead of a 422. Sort is an enum, so the allow-list is enforced by the type. |
| `BaseService` | no generic base; per-resource `actions/<things>.rs` | Laravel for Rust 0.1.x documents no trait covering every model, so a generic CRUD service would rely on internals. The generic parts live in `api_base` and `query_filter`. |
| `BaseService::MAX_PAGE_LIMIT`, `resolveLimit` | `query_filter::MAX_PAGE_LIMIT`, `QueryFilter::limit()` | |
| `BaseService::$withRelations / $listRelations / $listCounts` | `.with(...)` / `.with_count(...)` inside the action's query | See the relationships guide. |
| `BaseService::$keyFileMaps` + `UploadFileService` | `actions::uploads` + example `image` | `features/uploads`. |
| `CustomFormRequest` (camelCase → snake, publish → bool, reject unknown fields) | `#[serde(rename_all = "camelCase")]`, `bool` fields, fill structs | Unknown fields are **ignored**, not rejected: a fill struct only writes declared fields, so they cannot reach the database. Rejecting them is not documented. |
| `TranslationFormRequest` | `translations: BTreeMap<String, …Input>` with `allowed_keys("ar")` | `features/translations`. Base columns stay the default language (`en`). |
| `SetLocale` middleware (`X-Locale`, `en`/`ar`) | `set_locale` on the `api` group + `src/i18n` | Same header and languages; also reads `Accept-Language` when `x-locale` is absent, and answers `Content-Language`. |
| `lang/*` + `__()` | `lang/<code>.json` + `i18n::trans` | Compiled into the binary. Errors and validation messages use it; HTML pages and mail don't yet. |
| Astrotomic `Translatable` (`*_translations`, property fallback) | `example_translations` + `Example::localized` | Website reads the request's language with per-field fallback to the base column. Sorting by a translated column is not ported (see `features/translations`). |
| `BulkDeleteRequest` (`ids`, max 500, distinct, ≥ 1) | `BulkDeleteRequest` (`required, bail, max_items(500), distinct, each(min_value(1))`) | |
| FormRequest method switch (POST vs PUT) | two structs, `Store…` and `Update…` | Compiler knows which fields exist. |
| `PermissionType` enum (`SECTION,PERMISSION_NAME`) | `PermissionSection` + `Ability` + `Permission::name()` | |
| `EmailFactoryInterface::createEmail($data): Mailable` | `trait EmailFactory { type Data; type Mail: Mailable; fn create_email }` | |
| `Factories/Email/*` | `src/factories/email/` (one example) | |
| `EmailService` + `SendEmailJob` | `actions::email::send(factory, to, data)` | Sent in-request. Queueing is a later step (mail guide, "Queueing mail"). |
| `Exceptions\Handler::render` for `api/*` | `src/exceptions::register` via `with_errors` | 404/401/403/422 mapped; 5xx always "Server Error" (`errors.server_error`), in the request's language. See gaps in 05-api-json.md. |
| `Exceptions\Handler::report` + `ErrorAlertDispatcher` | Laravel logs every 5xx; add `errors.report_all(...)` for alerts | Not included. |
| `Http/Docs/Parameters.php` | `src/http/docs/parameters.rs` | |
| `Http/Docs/Schemas/*` | `src/http/docs/schemas/*` | Response schemas (List/Details aware) and request bodies. |
| `#[OA\Get(...)]` on controllers | `src/http/handlers/api/openapi/<things>.rs` | One `Resource` declaration per API module (the docs side of the dynamic `ApiController`), expanded by the private `crates/api_openapi`; custom operations for non-resource routes. Rust has no runtime attribute scanning, so `modules()` is one explicit list, guarded by the route-coverage test. |
| L5-Swagger generator, `l5-swagger:generate` | `crates/api_openapi` + `src/http/docs/openapi.rs`, `laravel openapi:generate` | Private path crate, serde_json only; no framework OpenAPI (none exists in 0.1.4). |
| `l5-swagger` UI at `/api/documentation` | `/docs` + `/openapi.json` | Swagger UI vendored under `public/vendor/swagger-ui`; spec built live. |
| Bearer `securitySchemes` | `bearerAuth` (`http`, `bearer`) on every admin operation except login | Real: `Authenticate::via::<AdminTokens>()` checks it. Opaque tokens, not Passport JWTs. |
| `routes/api.php` website vs `prefix('/admin')->middleware('auth:api')` | `website()` vs `/admin` → `auth/login` + `.middleware((Authenticate::via::<AdminTokens>(), ensure_admin_user)).group(signed_in)` | `ensure_admin_api_enabled` stays in front as a kill switch. |
| Passport `auth:api`, `createToken`, refresh tokens | `RequestGuard` + `personal_access_tokens` (SHA-256 access tokens) and hashed rotatable refresh tokens; no Passport | Laravel for Rust 0.1.4 documents request guards, not Passport/Sanctum. Refresh with `POST /api/admin/auth/refresh`. |
| `AdminAuthController::login` (401 bad credentials, 403 `only_admin`) | `POST /api/admin/auth/login` (same statuses, translated) | Plus a failed-login throttle (rate-limiting.md). |
| spatie `HasRoles`, `permission:` middleware | `User::roles` (`belongs_to_many`), `ensure_permission` + `AdminPolicy` | No role management endpoints yet. |
| `AdminUserSeeder` (`admin@…` / `password`) | `laravel install` / `laravel admin:create` | No default admin and no password in the repo. |

## Left out on purpose (AromaCare product domain)

Products, brands, categories, carts, orders, invoices, payments (MyFatoorah, Hesabe), loyalty,
care plans, prescriptions, promotions, WhatsApp, Telegram, Cloudflare cache, PII crypto, error
alerts, SMS/OTP, reports, CMS/home sections. None of these are in the base.
