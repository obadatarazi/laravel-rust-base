# 02 · Request flow

## AromaCare (PHP), for reference

`routes/api.php` → `AdminBrandController@store(BrandRequest)` → FormRequest validates (camelCase →
snake_case, `publish` → bool, unknown fields rejected) → `parent::baseStore()` →
`$this->service->create($validated)` (`BrandService` extends `BaseService`) →
`setResourceClass(BrandResource)->setSerializedGroup(Details)->successResponse($brand, 201)` →
`{success, message, data}`. Errors on `api/*` go through `Exceptions\Handler::render` →
`{success: false, error}`. Swagger reads `#[OA\...]` attributes on the controller and
`Docs/Schemas`.

## This base (Rust)

Example: `POST /api/admin/examples` with `{"title": "First Example"}`.

```
src/main.rs                      app::configure().run()
└─ src/app.rs                    routes, middleware, with_errors(exceptions::register)
   └─ src/routes/api.rs          /api prefix (Laravel) → /admin group
      ├─ ensure_admin_api_enabled            403 unless ADMIN_API_ENABLED=true (kill switch)
      ├─ Authenticate::via::<AdminTokens>()  401 unless a valid `Authorization: Bearer` token
      ├─ ensure_admin_user                   403 unless the user is an active admin
      ├─ ensure_permission(Example, Create)  403 unless a role grants MANAGE_EXAMPLE or
      │                                      PERMISSION_CREATE_EXAMPLE (or SUPER_ADMIN)
      └─ handlers::api::admin::examples::store(
             notifications: Section<Notifications>,
             Valid(input): Valid<StoreExampleRequest>)     ← validated before the handler runs
            ├─ invalid body → InvalidInput → exceptions → 422 {success:false, error, errors}
            └─ actions::examples::create(input, notify)
                 ├─ create!(Example { slug, ..input })     fill struct: only declared fields
                 └─ actions::email::send(SendExampleCreatedEmailFactory, to, example)  (optional)
            └─ api_base::created(ExampleResource::make(&example, SerializedGroup::Details))
               → 201 {success:true, message:null, data:{…}}
```

### Step by step

| Step | File | What happens | AromaCare equivalent |
| --- | --- | --- | --- |
| 1 | `src/routes/api.rs` | Route matched; Laravel adds `/api`; group adds `/admin` | `routes/api.php` |
| 2 | `src/http/middleware/admin_api.rs` | Admin gate, permission marker | `auth:api`, `permission:...` |
| 3 | handler arguments | `Valid<T>` validates the JSON body; `Query<T>` parses the filters; `Example` route binding loads the row or 404 | FormRequest, QueryFilter, route model binding |
| 4 | `src/actions/examples.rs` | Domain work, queries, side effects | `XService` / `BaseService` |
| 5 | `src/http/resources/*` | `ApiResource::make(model, group)` picks the fields | `XResource` + `SerializedGroup` |
| 6 | `src/http/api_base/responder.rs` | Wraps in the envelope, sets status | `ApiResponser` |
| 7 | `src/exceptions/mod.rs` | Any error on `/api/*` becomes `{success:false, …}` | `Exceptions\Handler::render` |
| 8 | `src/http/handlers/api/openapi` → `/openapi.json`, `/docs` | Documents the endpoint; `tests/docs.rs` checks it against `route:list` and real JSON | `#[OA\...]` + `Docs/Schemas` + L5-Swagger |

### A list request

`GET /api/admin/examples?search=foo&sort=title&direction=asc&limit=500&page=2`

1. `Query(filter): Query<ExampleFilter>`: `search` ≤ 100 chars, `sort` must be `id|created_at|title`
   (anything else is dropped, not an error), `limit` ≥ 1.
2. `actions::examples::find_all_paginated(&filter)` → `filter.apply(Example::query())` adds
   `title LIKE %foo% OR description LIKE %foo%`, `ORDER BY title ASC, id DESC`, then
   `.paginate(filter.limit())`. `limit()` clamps to 1..=200 (default 10). `paginate` reads
   `?page=` itself.
3. `api_base::paginated(page, SerializedGroup::List)` → `{success, statusCode, pagination{page,
   limit, pages, totalItems, items}}`.

The website list does the same through `find_all_published`, which adds `publish = true`, and
uses the website resource.
