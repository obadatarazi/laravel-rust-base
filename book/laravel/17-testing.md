# Chapter 17: Testing Laravel for Rust Applications

## You will learn

- How a feature test sends real HTTP requests through your whole application.
- How to assert status codes, JSON content and the database.
- How to fake queues and mail, act as a user, and control time.

## Why feature tests

Unit tests check one function. **Feature tests** check a whole request: routing, middleware, validation, the handler, the action and the response. Laravel for Rust lets you send requests to your application in-process, without opening a network port, so tests are fast and realistic.

```rust,laravel
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_application_returns_a_successful_response(app: Application) {
    app.get("/").await.assert_ok();
}
```

`app.get("/")` runs the full middleware, routing and error pipeline. `assert_ok()` checks for `200`.

## Test layout

- Unit tests in the same file as the code, inside `#[cfg(test)]` (Chapter 9).
- Feature tests in `tests/`, one file per resource: `tests/examples.rs`, `tests/admin_auth.rs`.

The project's test helpers live in `src/testing.rs`. Your tests build the application with those helpers so they get the test configuration:

```rust,laravel
fn admin_app() -> Application {
    app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
}
```

`with_env` overrides one variable for a single test application. Each test gets its own application and, with database refreshing enabled, its own database.

Run tests:

```bash
cargo test                  # everything
cargo test examples         # only tests whose names contain "examples"
```

## Making requests

Test requests look like application requests:

```rust,laravel
app.get("/api/examples").await;
app.get(format!("/api/examples/{}", id)).await;
app.post("/podcasts").json(json!({ "title": "Episode 1" })).await;
```

Set headers and send input in the same chain, and use `.acting_as(&user)` to skip the login step for a user:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

## Assertions

Chain assertions on the response:

```rust,laravel
app.get("/api/examples")
    .await
    .assert_ok()
    .assert_json(json!({
        "success": true,
        "statusCode": 200,
        "pagination": { "page": 1, "limit": 10, "pages": 1, "totalItems": 1 },
    }))
    .assert_json_path("pagination.items.0.title", "Visible")
    .assert_json_missing_path("pagination.items.0.publish");
```

Useful ones:

| Assertion | Checks |
| --- | --- |
| `assert_ok()`, `assert_not_found()` | The status code |
| `assert_redirect()` | A redirect happened |
| `assert_json(...)` | A subset of the JSON matches |
| `assert_json_path(path, value)` | One value at a path, such as `data.id` |
| `assert_json_missing_path(path)` | A field is absent, which proves it is hidden |

The `assert_json_missing_path` check is important. A published API must not leak fields such as `publish` or internal IDs, and a test is the only way to be sure.

## Factories and the database

Create data with factories (Chapter 14):

```rust,laravel
let draft = Example::factory().draft().create().await?;
let published = create!(Example::factory() { title: "Hello World", slug: "hello-world" }).await?;
```

Then assert on it:

```rust,laravel
app.get(format!("/api/examples/{}", draft.id)).await.assert_not_found();

app.get("/api/examples/slug/hello-world")
    .await
    .assert_ok()
    .assert_json_path("data.title", "Hello World");
```

The test above also shows the rule: **a draft must not be visible on the public website.** Test the rule, not just the happy path.

## Faking services

Replace side effects with fakes, so tests do not send real email or queue real jobs:

```rust,laravel
use laravel::queue;
use laravel::mail;

let queue = queue::fake();
let mail = mail::fake();
```

After the request, assert what happened: `queue.assert_pushed::<Job>()`, or check the mail the fake recorded. Chapter 16 showed the queue fake.

## Time

Never call the system clock directly. Use `laravel::now()` so tests can move time. The framework's `testing.md` "Time travel" section shows `app.travel(...)`. Test expiry (a token that is valid for one hour) by moving time, not by sleeping.

## Testing errors and validation

A `422` test checks that invalid input is rejected and the message is correct. Send bad input, then assert the status and the error keys:

```rust,laravel
app.post("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .json(json!({}))
    .await
    .assert_unprocessable();
```

The framework's `testing.md` lists `assert_status(code)` for any status and named helpers such as `assert_unprocessable()` for the common ones.

Always test the failure path of every endpoint you add. Most bugs live there.

## The quality gate

The project's `scripts/check.sh` runs what CI runs:

```bash
scripts/check.sh
```

It checks formatting (`cargo fmt`), lints with warnings as errors (`cargo clippy -- -D warnings`), runs the OpenAPI crate's tests, runs the app tests, and confirms `docs/openapi.json` is up to date. A change is not finished until it passes.

## Try it

1. Write a feature test for `GET /api/examples` that creates two published examples and one draft, then asserts `totalItems` is 2.
2. Write a test that a `POST` with an empty body returns `422`.
3. Run `scripts/check.sh` and read every step's output.

## Checkpoint

1. What does a feature test cover that a unit test does not?
2. Why assert that a field is missing, not only that the expected fields are present?
3. Why use `laravel::now()` instead of the system clock in code that tests will exercise?
