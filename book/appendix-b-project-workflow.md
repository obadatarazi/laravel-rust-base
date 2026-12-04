# Appendix B: Working on This Project

This appendix is a field guide to the **laravel-rust-base** project. Read it once before your first change, then keep it open while you work. It covers the structure, the daily workflow, and a step-by-step way to add a feature, with a worked example you can run.

## 1. The big picture

The project is a Laravel for Rust application with an Inertia and React frontend. Its backend follows one pattern, borrowed from the AromaCare PHP project:

```text
request → route → middleware → handler → action → model
                                          ↓
                       request struct (input) · filter (lists)
                       resource (JSON out) · docs (OpenAPI) · tests
```

Each layer has one job:

| Layer | Folder | Job |
| --- | --- | --- |
| Route | `src/routes/api.rs` | Maps a URL and method to a handler. Lists URIs, nothing else. |
| Middleware | `src/http/middleware/` | Checks things before the handler: kill switch, login token, admin, permission. |
| Request | `src/http/requests/admin/` | Describes and validates the input. |
| Handler | `src/http/handlers/api/` | Reads typed input, calls one action, returns the response. Stays short. |
| Action | `src/actions/` | The real work: queries, rules, side effects. Plain async functions. |
| Model | `src/models/` | A table as a Rust struct, with its factory in the same file. |
| Filter | `src/http/query_filter/` | Turns `?search=&sort=&limit=` into a safe database query. |
| Resource | `src/http/resources/` | Decides which fields leave the API, and in which shape. |
| Envelope | `src/http/api_base/` | Wraps every response as `{ success, message, data }`. |
| Docs | `src/http/handlers/api/openapi/` and `src/http/docs/` | Describes the API for OpenAPI. The JSON is generated, never hand-written. |
| Tests | `tests/` | Sends real requests through the whole stack. |

The rule that holds it together: **handlers stay thin, actions do the work, and the generated documentation and tests check that the layers agree.**

## 2. Where everything lives

```text
laravel-rust-base/
├── src/
│   ├── app.rs                 configuration: routes, middleware, errors, migrations
│   ├── lib.rs                 declares every module (a file not declared here is ignored!)
│   ├── routes/                api.rs (the /api routes), web.rs, channels.rs
│   ├── http/
│   │   ├── handlers/api/      website and admin handlers, plus openapi/ (docs modules)
│   │   ├── requests/admin/    store and update input structs
│   │   ├── resources/         JSON shapes (admin and website/)
│   │   ├── query_filter/      filters, sorting, catalog.rs (list of all filters)
│   │   ├── middleware/        admin_api.rs (permission checks), locale.rs
│   │   ├── api_base/          the response envelope
│   │   └── docs/              OpenAPI schemas and shared parameters
│   ├── actions/               domain work, one file per resource
│   ├── models/                one file per model: model, factory, policy
│   ├── constant/              permission sections, roles, serialized groups
│   ├── exceptions/            error envelope
│   ├── i18n/                  languages
│   ├── console/               artisan-style commands (admin:create, install, openapi:generate)
│   └── config/                configuration structs
├── database/migrations/       forward-only schema changes
├── lang/en.json, ar.json      every API message, in both languages
├── features/                  one README per feature: what it does, how to remove it
├── docs/                      the project's own guides (read 03-adding-a-resource.md)
├── crates/api_openapi/        a small private library that builds the OpenAPI document
├── tests/                     feature tests (examples.rs, admin_auth.rs, docs.rs, ...)
└── scripts/check.sh           the release gate: formatting, linting, tests, docs check
```

Two folders deserve special attention:

- **`features/`** explains each optional area. If you want to know how auth works, read `features/auth/README.md` before the code.
- **`docs/03-adding-a-resource.md`** is the official checklist for every new resource. This appendix summarises it; the original is the source of truth.

## 3. The framework docs

Laravel for Rust ships its own documentation, matching the exact version the project uses (0.1.4). Find it with:

```bash
cargo metadata --format-version 1 --offline \
  | python3 -c "import json,sys; [print(p['manifest_path'].rsplit('/',1)[0]+'/docs') for p in json.load(sys.stdin)['packages'] if p['name']=='laravel-rust']"
```

Open `documentation.md` in that folder for the table of contents. Look up an API there before you use it. Never guess a framework API from PHP Laravel or from another Rust framework.

## 4. Daily workflow

Follow this loop for every change:

1. **Pull the latest code** and check the branch: `git status` and `git pull`.
2. **Start the app**: `laravel dev`. It runs the server, the queue worker and the frontend. Open `http://127.0.0.1:8000`.
3. **Read before you write**: find a similar file (for example `examples`) and copy its pattern.
4. **Change one thing at a time.** Small steps make errors easy to find.
5. **Run the fast checks** while you work: `cargo test <name>` runs only the tests whose name matches.
6. **Run the gate** before you finish: `scripts/check.sh`. It must end with `All checks passed.`
7. **Regenerate docs** when you change an API: `laravel openapi:generate`, then review the diff in `docs/openapi.json`.
8. **Ask before committing or pushing.** Commit and push only when the owner asks.

### The commands you will use

Commands in this book follow the colour legend from the introduction: the command name is teal, the action word has its own colour, and names you choose are orange.

```bash
laravel new my-app --rust         # create a project
laravel dev                       # run server, worker and frontend
laravel route:list -v             # list routes with their middleware
laravel make:migration create_tags_table
laravel migrate                   # apply new migrations
laravel openapi:generate          # rebuild docs/openapi.json
laravel admin:create --email you@example.com --name "Your Name"
cargo test tags                   # run tests whose name contains "tags"
cargo fmt                         # format Rust code
cargo clippy --all-targets        # lint Rust code
scripts/check.sh                  # the full gate
```

## 5. How to create a new feature

Use this order every time. It works for a new resource, a new field, or a new endpoint.

| Step | Question to answer | Where |
| --- | --- | --- |
| 1 | What data does it store? | Plan the table: names, types, required, unique |
| 2 | What do users send and receive? | Plan the request and the resource fields |
| 3 | Which permission controls it? | `src/constant/permission_type.rs` |
| 4 | Is there a similar feature to copy? | `examples` is the reference resource |
| 5 | Is it a standard CRUD action? | If not, make a sub-resource module, never a custom verb on an existing handler |
| 6 | Does a test describe the rule? | Write the test before or with the code |
| 7 | Does the documentation match? | `docs/openapi.json` via the generator |
| 8 | Does the gate pass? | `scripts/check.sh` |

## 6. Try it: add a `Tag` resource

This example adds a small resource called **Tags** with a single field, `name`. It touches every layer once. Work through it in order.

**Step 1. Create the migration.**

```bash
laravel make:migration create_tags_table
```

Open the new file in `database/migrations/` and write:

```rust,laravel
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await
}
```

Run `laravel migrate`.

**Step 2. Create the model.** Create `src/models/tag.rs`, copying the shape of `src/models/example.rs`:

```rust,laravel
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Export it in `src/models/mod.rs` with `mod tag;` and `pub use tag::Tag;`.

**Step 3. Create the request.** Create `src/http/requests/admin/tag_request.rs`:

```rust,laravel
use laravel::prelude::*;

use crate::models::Tag;

#[laravel::input(fills = Tag)]
#[validate(anyone)]
pub struct StoreTagRequest {
    #[validate(required, max_length(100), unique(Tag::name))]
    pub name: String,
}
```

Export it from `src/http/requests/admin/mod.rs`.

**Step 4. Create the action.** Create `src/actions/tags.rs`:

```rust,laravel
use laravel::model::create;
use laravel::prelude::*;

use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(input: StoreTagRequest) -> laravel::Result<Tag> {
    create!(Tag { ..input }).await
}
```

Declare `pub mod tags;` in `src/actions/mod.rs`.

**Step 5. Create the handler.** Create `src/http/handlers/api/admin/tags.rs`, and declare it in `src/http/handlers/api/admin/mod.rs`:

```rust,laravel
use laravel::http::Created;
use laravel::prelude::*;

use crate::actions;
use crate::http::requests::admin::StoreTagRequest;
use crate::models::Tag;

pub async fn store(Valid(input): Valid<StoreTagRequest>) -> laravel::Result<Created<Tag>> {
    let tag = actions::tags::store(input).await?;

    Ok(Created(tag))
}
```

The project rule is that every response goes through an envelope and a resource. The `Created` response type comes from the framework's `responses.md` ("Created and no content"); check its exact form there. For a first version, returning the model is enough to learn the flow. Before the project is released, add a `TagResource` in `src/http/resources/`, as `example_resource.rs` shows.

**Step 6. Add the route.** In `src/routes/api.rs`, inside the admin group, add the route next to the other admin resources. Keep permissions on each action, as the existing code does. Then check it:

```bash
laravel route:list --path=tags
```

**Step 7. Write the test.** Create `tests/tags.rs`:

```rust,laravel
use app::models::Tag;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_can_create_a_tag(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({ "name": "rust" }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn a_tag_name_is_required(app: Application) -> laravel::Result<()> {
    app.post("/api/admin/tags")
        .acting_as(&app::testing::super_admin().await?)
        .json(json!({}))
        .await
        .assert_unprocessable();

    Ok(())
}
```

Run it:

```bash
cargo test tags
```

If a test fails, read the message. It names the status you got and the one you expected.

**Step 8. Run the gate.** When the tests pass:

```bash
scripts/check.sh
```

A new admin route without OpenAPI documentation makes the docs tests fail. That is the safety net working. Finish the docs in `src/http/handlers/api/openapi/` (copy `examples.rs`), register the module in `modules()`, then run `laravel openapi:generate` and the check again.

## 7. Try it: add a field to an existing resource

Adding a field is the most common change. This example adds a `subtitle` to `examples`.

1. **Migration**: `laravel make:migration add_subtitle_to_examples_table`. Write a new migration that adds the column. Never edit an old migration that has already run; the framework's rule is forward-only.
2. **Model**: add `pub subtitle: Option<String>,` to `src/models/example.rs`. Optional fields are `Option`.
3. **Request**: add the field to `StoreExampleRequest` and `UpdateExampleRequest` in `src/http/requests/admin/example_request.rs`, with rules if needed.
4. **Resource**: add it to the admin and website resources, `src/http/resources/example_resource.rs` and `website/example_resource.rs`.
5. **Language**: add the field name under `attributes` in both `lang/en.json` and `lang/ar.json`.
6. **Test**: add an assertion to `tests/examples.rs` that the field is returned.
7. **Docs**: add the property to the schema in `src/http/docs/schemas/example.rs`, then run `laravel openapi:generate`.
8. **Gate**: `scripts/check.sh`.

## 8. Common mistakes and how to fix them

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| Your file is ignored; nothing happens | The module is not declared in its parent `mod.rs` or `lib.rs` | Add `pub mod` or `mod` |
| "this function can't handle requests" | Body-reading argument is not last | Move `Valid<T>` last, or add `#[debug_handler]` |
| `route:list` misses your route | Route was added outside the registered group | Check `src/routes/api.rs` |
| Docs test fails after a new route | Route has no OpenAPI module | Register it in `modules()`, then regenerate |
| 422 with an unexpected message | Translation key missing | Add it to both `lang/en.json` and `lang/ar.json` |
| Admin gets 403 | Permission missing | Give the role `MANAGE_<SECTION>` or the specific permission |
| `scripts/check.sh` fails on `fmt` | Formatting | Run `cargo fmt`, then check again |
| Tests pass but the app behaves differently | Test used a fake or factory state that differs from production | Read the test setup and seed data |

## 9. Checklist before you say "done"

- [ ] The change follows an existing pattern, from `examples` or the docs.
- [ ] Every new module is declared.
- [ ] Every admin action has a permission and a `403` test.
- [ ] Every new field is in both language files.
- [ ] `laravel openapi:generate` was run, and the diff was reviewed.
- [ ] `scripts/check.sh` ends with `All checks passed.`
- [ ] You asked the owner before committing or pushing.

## 10. Where to go next

- Read `features/auth/README.md` before touching login, tokens or permissions. Those areas are real but not audited.
- Read `docs/07-conventions.md` for naming rules.
- Read `docs/08-testing.md` for how the tests are organised.
- Read the framework's `documentation.md` when an API is unclear.
