# 03 · Adding a resource

Example: a `Category` resource at `/api/categories` and `/api/admin/categories`.
Copy each `example` file, rename, and adjust. Every step names the file to copy from.

## 1. Migration

```sh
laravel make:migration create_categories_table
```

Edit the generated `database/migrations/<timestamp>_create_categories_table.rs`
(copy columns from `2026_12_02_000000_create_examples_table.rs`). `build.rs` rebuilds the app when
migrations change. Run `laravel migrate`.

## 2. Model and factory

Copy `src/models/example.rs` → `src/models/category.rs`. Rename `Example`/`ExampleFactory`, set
the fields to match the table (`Option<T>` for nullable, `#[default]` for columns with a DB
default). Keep scopes such as `is_published()` if the table has `publish`.

```rust
// src/models/mod.rs
mod category;
pub use category::{Category, CategoryFactory};
```

## 3. Query filter (AromaCare `CategoryFilter`)

Copy `src/http/query_filter/example_filter.rs` → `category_filter.rs`:

- fields = allowed filters (`search`, `publish`, …) plus `sort`, `direction`, `limit`;
- `CategorySort` enum = sortable columns (the allow-list);
- `impl QueryFilter` (two one-line methods);
- `apply()` = conditions + ordering, always ending with a unique tie-breaker (`id`).
- a `CATALOG` (`FilterCatalog`) listing every filterable field with its type, defaults, allowed
  values / sort columns, and whether it is website, admin, list, or export. This is the source of
  truth for `GET /api/options/categories`, `GET /api/admin/options/categories`, and the OpenAPI
  query parameters. Add `CategoryFilter::CATALOG` to `catalogs()` in
  `src/http/query_filter/catalog.rs`.

```rust
// src/http/query_filter/mod.rs
mod category_filter;
pub use category_filter::{CategoryFilter, CategorySort};
```

## 4. Requests (AromaCare `Admin/CategoryRequest`)

Copy `src/http/requests/admin/example_request.rs` → `category_request.rs`:

- `StoreCategoryRequest`: required fields as plain types, optional ones `Option<T>` or `Sometimes<T>`.
- `UpdateCategoryRequest`: every field `Sometimes<T>` so missing fields keep their value.
- Keep `#[laravel::input(fills = Category)]`, `#[validate(anyone)]`,
  `#[serde(rename_all = "camelCase")]`.
- For `unique` on update, use `ignore = route("category")`.
- Give every rule a translation key as its message so 422s follow `x-locale`:
  `required.message("validation.required")`, `max_length(255).message("validation.max_length|max=:max")`,
  `unique(..).message("validation.unique")`, and `#[validate(invalid = "validation.boolean")]` on
  `bool` fields. Add new field names under `attributes` in **both** `lang/en.json` and
  `lang/ar.json` (`"name": "الاسم"`). A new rule needs a new `validation.<rule>` key in both files;
  `cargo test` fails if one file lacks a key or a `:placeholder`.
- Translated text (name per language)? Add a `translations` map and a `<thing>_translations`
  table, exactly like `examples`: [features/translations](../features/translations/README.md#make-your-own-resource-translated).

Export both from `src/http/requests/admin/mod.rs`. `BulkDeleteRequest` is shared; do not copy it.

## 5. Resources (AromaCare `CategoryResource` + `Website/CategoryResource`)

Copy `src/http/resources/example_resource.rs` and `resources/website/example_resource.rs`.
Fields that only appear in Details are `Option<…>` with `skip_serializing_if`, filled with
`group.is_details().then(...)`. Export from each `mod.rs`.

For translated text, the website resource reads `i18n::current()` (the request's language) and
the admin resource shows every language under `translations`; see the two example resources.

## 6. Actions (AromaCare `CategoryService`)

Copy `src/actions/examples.rs` → `src/actions/categories.rs` and replace `Example` with
`Category`. Keep only the functions you need. Declare `pub mod categories;` in
`src/actions/mod.rs`.

## 7. Handlers (AromaCare `CategoryController` + `AdminCategoryController`)

- Website: copy `src/http/handlers/api/examples.rs` → `api/categories.rs`; add
  `pub mod categories;` to `api/mod.rs`.
- Admin: copy `api/admin/examples.rs` → `api/admin/categories.rs`. If you need export or bulk
  delete, copy `example_exports.rs` → `category_exports.rs` and `example_bulk_deletes.rs` →
  `category_bulk_deletes.rs`. Declare them in `api/admin/mod.rs`.

Handlers must stay a few lines each: input → action → `api_base::ok/created/paginated`.

## 8. Permission section (AromaCare `$permissionPrefix`)

```rust
// src/constant/permission_type.rs
pub enum PermissionSection { Example, Category }
// code(): Self::Category => "CATEGORY",
// and add it to PermissionSection::ALL (super admins and `GET /api/admin/auth/me` list it)
```

Permissions are enforced: an admin needs a role granting `MANAGE_CATEGORY` or the action's
`PERMISSION_…_CATEGORY` (a `SUPER_ADMIN` role has all). In tests, sign in with
`app::testing::super_admin()` or `admin_with(&["PERMISSION_SHOW_CATEGORY"])` and `.acting_as(..)`,
and add one 403 case per permission (see `permissions_are_enforced_per_action` in
`tests/admin_auth.rs`).

## 9. Routes

In `src/routes/api.rs`:

```rust
fn website(route: &mut Router) {
    // existing examples...
    route.get("/options/categories", options::categories); // add a handler next to options::examples
    {
        use crate::http::handlers::api::categories;
        resource!(categories::{index, show});
    }
}

// inside mod admin::signed_in (bearer token + active admin already required there)
{
    use crate::http::handlers::api::admin::{categories, category_exports, category_bulk_deletes};
    let can = |ability| ensure_permission(Permission::new(PermissionSection::Category, ability));

    route.get("/options/categories", options::categories).middleware(can(Ability::Show));
    route.get("/categories/export", category_exports::show).middleware(can(Ability::Show));
    route.post("/categories/bulk-delete", category_bulk_deletes::store).middleware(can(Ability::Delete));
    resource!(categories)
        .middleware_for([Action::Index, Action::Show], can(Ability::Show))
        .middleware_for([Action::Store], can(Ability::Create))
        .middleware_for([Action::Update], can(Ability::Update))
        .middleware_for([Action::Destroy], can(Ability::Delete));
}
```

`resource!` takes the route name from the module name, so import the module as `categories` in a
small block. Never write `resource!(admin::categories)` (Laravel would treat `admin` as a parent
resource).

## 10. Docs (Swagger / OpenAPI)

AromaCare: `#[OA\...]` on the controllers + `Docs/Schemas/CategorySchema.php`, then
`l5-swagger:generate`. Here the private library `crates/api_openapi` expands one declaration into
every operation, so you don't write per-endpoint docs.

1. **Schemas.** Copy `src/http/docs/schemas/example.rs` → `category.rs`:
   - `CATEGORY` (admin resource) and `WEBSITE_CATEGORY`: one `Property` per JSON key; set
     `only: Some(Group::Details)` (or `List`) on group-only keys;
   - `STORE_CATEGORY` / `UPDATE_CATEGORY`: one `Field` per request field (`required`, rules in
     words), `form: true` if a URL-encoded form works too.

   Export them from `schemas/mod.rs`. Reuse `BULK_DELETE` / `BULK_DELETE_RESULT`.
2. **API module.** Copy `src/http/handlers/api/openapi/examples.rs` → `categories.rs` and change:

   ```rust
   Resource::new("categories", "category")
       .tag("Categories", "…")
       .key(Kind::Integer, "Category id.", "1")
       .side(Side::website("/api", &WEBSITE_CATEGORY)
           .actions(&[Action::Index, Action::Show])
           .list_params(&parameters::query_params(CategoryFilter::CATALOG, FilterSide::Website, FilterTarget::List)))
       .side(Side::admin("/api/admin", &CATEGORY)
           .actions(&Action::ALL)
           .list_params(&parameters::query_params(CategoryFilter::CATALOG, FilterSide::Admin, FilterTarget::List))
           .store(&STORE_CATEGORY)
           .update(&UPDATE_CATEGORY)
           .permissions(admin_permission))      // same mapping as middleware_for in routes
       .operation(/* export, bulk-delete, slug lookup… */)
       .into_module()
   ```

   That gives index/show (`GET`), store (`POST`, 201), update (`PUT` + `PATCH`) and destroy
   (`DELETE`), each with its parameters, body, envelope, and the errors the app returns
   (400/413/422 with a body, 403 on admin, 404 with a route key, 500 always). Query parameters
   come from the catalog (`parameters::query_params`); also document `GET /api/options/categories`
   and `GET /api/admin/options/categories`. The app still answers `HEAD` on every `GET`, but the
   spec omits `HEAD` so Swagger UI stays readable.
3. **Register.** In `src/http/handlers/api/openapi/mod.rs`: `mod categories;` and
   `categories::module()` in `modules()`.
4. **Generate.** `laravel openapi:generate` is the only way to update `docs/openapi.json`. Never
   hand-write or hand-edit that file. The generator does not scan every Rust file; without the
   `modules()` line (and `catalogs()` for filters) the new operations will not appear.
   `/openapi.json` and `/docs` (which loads the generated `/openapi.json`) also update on the
   next server start from the live generator.
5. **Tests.** In `tests/docs.rs`, copy the example lines in
   `documented_query_parameters_match_the_filter` (filter struct literal),
   `documented_sort_columns_match_the_filter`, `generated_schemas_follow_the_schema_docs`, and
   the live-JSON tests.

`cargo test` fails on its own if you forget step 2 or 3 (a route or method without docs), if a
documented method isn't routed, if `area`/`permission` disagree with the route's middleware, or
if you skip step 4.

## 11. Tests

Copy `tests/examples.rs` → `tests/categories.rs`. Then:

Copy the language cases you need from `tests/i18n.rs` (Arabic 422, translated content).

```sh
scripts/check.sh
laravel route:list
```

## Checklist

- [ ] migration, `laravel migrate`
- [ ] model + factory, exported
- [ ] filter + `CATALOG`, exported and added to `catalogs()`
- [ ] Store/Update requests, exported
- [ ] admin + website resources, exported
- [ ] actions module, declared
- [ ] website + admin handlers (+ export / bulk + `options`), declared
- [ ] `PermissionSection` variant (+ `PermissionSection::ALL`)
- [ ] `GET /api/options/<things>` and `GET /api/admin/options/<things>`
- [ ] admin routes inside `signed_in`, with per-action permissions; a 403 test without the permission
- [ ] docs schemas + `Resource` declaration using `query_params` from the catalog + Options operations + `modules()` line + `laravel openapi:generate` + docs tests
- [ ] `lang/en.json` + `lang/ar.json`: new `attributes` (and any new `validation.*` key)
- [ ] (translated text) `<thing>_translations` migration + model + `translations` field
- [ ] feature tests pass, `scripts/check.sh` green
