# Chapter 18: Build a Resource, End to End

This chapter builds a real feature: **categories**, served publicly at `/api/categories` and managed by admins at `/api/admin/categories`. The project's own `docs/03-adding-a-resource.md` is the authoritative checklist. Follow it step by step. Each step below says which file to copy.

The `examples` resource already does everything. Your job is to copy it, rename it, and understand each part.

## Step 0: Plan the resource

Write down the fields before you type anything:

| Field | Type | Rules |
| --- | --- | --- |
| `id` | integer | assigned by the database |
| `name` | text | required, at most 255 characters, unique |
| `slug` | text | generated from the name |
| `publish` | boolean | defaults to `false` |
| `created_at`, `updated_at` | timestamps | automatic |

A plan saves hours. Most bugs in Laravel for Rust projects are a field that existed in one layer and not another.

## Step 1: Migration

```bash
laravel make:migration create_categories_table
```

Edit the generated file, copying the columns from the example migration:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
            table.string("slug").index();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
```

Then run `laravel migrate`.

## Step 2: Model and factory

Copy `src/models/example.rs` to `src/models/category.rs`. Rename `Example` to `Category`, set the fields to match the table, and keep the factory. Then export it from `src/models/mod.rs`:

```rust,laravel
mod category;
pub use category::{Category, CategoryFactory};
```

Keep the model, its scopes, its policy and its factory in one file. Chapter 14 shows the pattern.

## Step 3: Filter

The filter struct turns `?search=…&sort=…&limit=…` into a database query. Copy `src/http/query_filter/example_filter.rs` to `category_filter.rs` and change:

- the filterable fields (for example `search`);
- the allow-listed sort columns (`id`, `name`, `created_at`), since anything else is dropped;
- the `apply` method, which adds the conditions and always ends with `id` as the tie-breaker;
- a `CATALOG` listing every filter. The catalog feeds the OpenAPI document and the `options` endpoint, so keep it accurate.

Add the catalog to `catalogs()` in `src/http/query_filter/catalog.rs`. The project's test `documented_sort_columns_match_the_filter` fails if they disagree.

## Step 4: Requests

Copy `src/http/requests/admin/example_request.rs` to `category_request.rs`:

- `StoreCategoryRequest`: required fields as plain types, optional fields as `Option<T>`.
- `UpdateCategoryRequest`: every field as `Sometimes<T>`, so a missing field keeps its value.
- `unique` on update uses `ignore = route("category")`, so a category is not "taken" by itself.
- Every rule has a translation key as its message.

Add the field names under `attributes` in **both** `lang/en.json` and `lang/ar.json`. Export the types from `src/http/requests/admin/mod.rs`.

## Step 5: Resources

A resource decides which fields reach the client. Copy the two example resources:

- `src/http/resources/example_resource.rs` to the admin `category_resource.rs`;
- `src/http/resources/website/example_resource.rs` to the website version.

Fields that appear only in the details view are `Option` values, filled when the group is `Details`. The website version shows only published categories, in the request's language.

## Step 6: Actions

Copy `src/actions/examples.rs` to `src/actions/categories.rs`, keep only the functions you need, and declare `pub mod categories;` in `src/actions/mod.rs`.

An action is a plain async function. It is where the work happens, so it can be tested without HTTP:

```rust,laravel
pub async fn create(input: StoreCategoryRequest) -> laravel::Result<Category> {
    create!(Category { ..input }).await
}
```

## Step 7: Handlers

Handlers are thin. Copy `src/http/handlers/api/examples.rs` to `api/categories.rs` for the website, and `api/admin/examples.rs` to `api/admin/categories.rs` for admins. Declare both in their `mod.rs` files.

A handler reads input, calls one action, and returns the envelope:

```rust,laravel
pub async fn store(Valid(input): Valid<StoreCategoryRequest>) -> laravel::Result<Created<CategoryResource>> {
    let category = actions::categories::create(input).await?;

    Ok(api_base::created(CategoryResource::make(&category, SerializedGroup::Details)))
}
```

Check the shape: `api_base::created` returns `201` with `{ success, message, data }`. The project's rule is that every API response goes through a resource and an envelope.

## Step 8: Permissions

Add a variant to `PermissionSection` in `src/constant/permission_type.rs`, and to `PermissionSection::ALL`:

```rust,laravel
pub enum PermissionSection {
    Example,
    Category,
}
```

Now an admin needs `MANAGE_CATEGORY`, or `PERMISSION_SHOW_CATEGORY` for reading, and so on. `SUPER_ADMIN` has everything automatically.

## Step 9: Routes

In `src/routes/api.rs`, add the public routes inside `website`, and the admin routes inside `admin::routes` with a permission on each action:

```rust,laravel
// website
{
    use crate::http::handlers::api::categories;
    resource!(categories::{index, show});
}

// admin, inside the signed-in group
{
    use crate::http::handlers::api::admin::categories;
    resource!(categories)
        .middleware_for([Action::Index, Action::Show], can(Ability::Show))
        .middleware_for([Action::Store], can(Ability::Create))
        .middleware_for([Action::Update], can(Ability::Update))
        .middleware_for([Action::Destroy], can(Ability::Delete));
}
```

Import the module as `categories` in a small block. Never write `resource!(admin::categories)`. The framework would treat `admin` as a parent resource.

Run `laravel route:list` and confirm each route appears with its middleware.

## Step 10: Documentation

The OpenAPI document is **generated** from code. Never edit `docs/openapi.json` by hand. The steps:

1. Copy `src/http/docs/schemas/example.rs` to `category.rs` and describe the JSON and request fields.
2. Copy `src/http/handlers/api/openapi/examples.rs` to `categories.rs` and declare the resource and its operations, using the catalog for query parameters.
3. Register the module in `src/http/handlers/api/openapi/mod.rs`, in `modules()`. Without this line, the operations do not appear.
4. Run `laravel openapi:generate`.

The framework has no per-route annotations. A single declaration produces every operation with its parameters and error statuses.

## Step 11: Tests

Copy `tests/examples.rs` to `tests/categories.rs` and write at least:

- a public list test (published only);
- a draft test (`404` on the website);
- a create test with a `201`;
- a `422` test for invalid input;
- a `403` test per permission, for a user who lacks it.

```rust,laravel
#[laravel::test]
async fn a_user_without_permission_cannot_create_a_category(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/categories")
        .acting_as(&app::testing::admin_with(&[]).await?)
        .json(json!({ "name": "Books" }))
        .await
        .assert_forbidden();

    Ok(())
}
```

`admin_with` takes a list of permission names, such as `"PERMISSION_SHOW_CATEGORY"`, and creates an active admin holding exactly those. An empty list gives an admin with no permissions. The repository's `tests/admin_auth.rs` uses it this way.

## Step 12: The gate

```bash
scripts/check.sh
```

Everything must pass. If `check.sh` is green, the resource is consistent across routes, validation, permissions, documentation and tests.

## The checklist

Use the project's checklist from `docs/03-adding-a-resource.md`. Tick each line:

- migration, `laravel migrate`
- model and factory, exported
- filter and `CATALOG`, added to `catalogs()`
- store and update requests, exported, with translations
- admin and website resources, exported
- actions module, declared
- website and admin handlers, declared
- `PermissionSection` variant
- admin routes with per-action permissions
- docs schemas, module, `modules()` entry, `laravel openapi:generate`
- language files: `attributes` in both `en` and `ar`
- feature tests, including `403` cases
- `scripts/check.sh` green

## Try it

Do the whole checklist for a `Tag` resource with one field, `name`. It is small on purpose: the aim is to see every layer once.

## Checkpoint

1. In which order do the layers run for a `POST /api/admin/categories` request?
2. Why does the action take the validated input rather than the raw request?
3. Why must the OpenAPI document be generated, not edited by hand?
