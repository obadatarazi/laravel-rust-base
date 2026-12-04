# Chapter 15: Responses, Authentication and Permissions

## You will learn

- The response types you return from handlers: `Json`, `Created`, `NoContent`, redirects and Inertia pages.
- How the admin API authenticates with bearer tokens, and checks admin users and permissions.
- Which parts of this protection are real, and which are not yet audited.

## Responses

A handler returns anything that implements `IntoResponse`. The common ones:

```rust,laravel
use laravel::http::{Created, NoContent};
use laravel::prelude::*;

// 200 with JSON
pub async fn show(example: Example) -> Json<ExampleResource> { /* … */ todo!() }

// 201 with JSON
pub async fn store() -> Created<ExampleResource> { todo!() }

// 204, no body
pub async fn destroy() -> NoContent { NoContent }
```

| Return | Status | Use for |
| --- | --- | --- |
| `Json<T>` | 200 | Any `Serialize` value |
| `Created` | 201 | After creating a resource |
| `NoContent` | 204 | After deleting |
| `redirect!(…)` | 302 | After a form submission |
| `inertia::render(…)` | 200 | A React, Vue or Svelte page with its props |
| `Html::raw(…)` | 200 | HTML you trust |

Fields marked `#[serde(skip)]` never reach JSON. The `User` model uses this for its password.

In this project, API responses never return a bare `Json<T>`. They go through `api_base::ok`, `created` or `paginated`, which wrap the data in the `{ success, message, data }` envelope. That is a project rule, not a framework rule, and it keeps every client's parser simple.

## Who is calling?

Two kinds of routes exist:

- `web` routes use a **session** and cookies. Forms and Inertia pages use these. `Authenticated<User>` redirects guests to the login page.
- `api` routes are **stateless**. Clients send a token in a header.

The admin API in this project is an `api` route. Its auth design is documented in `features/auth/README.md`:

1. A user logs in with `POST /api/admin/auth/login` (email and password). The password is checked against a hash.
2. The server creates a random **access token**, stores only its SHA-256 **hash** in the `personal_access_tokens` table, and returns the token once.
3. Every later request sends `Authorization: Bearer <token>`. A **request guard** hashes the header value and looks it up.
4. A **refresh token** is rotated on each use. Reuse of an old refresh token revokes the family.

Storing only the hash means a leaked database does not leak live tokens. This is the pattern the framework's `authentication.md` recommends.

## The route protection

From `src/routes/api.rs`, the admin group is layered:

```rust,laravel
resource!(examples)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create))
    .middleware_for([Action::Update], can(Ability::Update))
    .middleware_for([Action::Destroy], can(Ability::Delete));
```

Each request then passes these checks in order:

1. `ensure_admin_api_enabled`: a kill switch that closes the whole admin API when `ADMIN_API_ENABLED` is false.
2. `Authenticate::via::<AdminTokens>()`: a valid bearer token, otherwise `401`.
3. `ensure_admin_user`: the user must be an active admin, otherwise `403`.
4. `ensure_permission(...)`: the user must hold the permission for this action, otherwise `403`.

Permissions come from a `PermissionSection` enum (for example `Example`) and an `Ability` (`Show`, `Create`, `Update`, `Delete`). A role grants `MANAGE_EXAMPLE` (all abilities for the section) or one specific `PERMISSION_CREATE_EXAMPLE`. The `SUPER_ADMIN` role grants everything.

## Creating the first admin

The project never stores a password. Create the first admin from the command line:

```bash
laravel migrate
laravel admin:create --email you@example.com --name "Your Name"
```

The command creates the user and gives them the `SUPER_ADMIN` role. Follow its prompts for the password, which it never stores in the repository. The project's `laravel install` command does the same steps in a guided way.

Then log in:

```bash
curl -s -X POST http://127.0.0.1:8000/api/admin/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"you@example.com","password":"<your password>"}'
```

Set `ADMIN_API_ENABLED=true` in your `.env` first. It is `false` by default.

## Testing as a user

Tests skip the guard by acting as a user directly:

```rust,laravel
app.get("/api/admin/examples")
    .acting_as(&app::testing::super_admin().await?)
    .await
    .assert_ok();
```

This is the form the project's `AGENTS.md` prescribes.

Chapter 17 covers this. Always write one `403` test per permission, so that a missing check fails a test.

## What is not finished

The project's `features/auth/README.md` says plainly that this auth is **real but not audited**. Before a public launch you still need:

- a security review of the login, reset and token flows;
- rate limits tuned for your traffic (the README lists them under "Limits");
- secret management for `APP_KEY` and mail credentials;
- a plan for lost 2FA devices and recovery codes.

Calling your app "secure" because it uses tokens and hashes would be an overstatement. Security is a process.

## Try it

1. Read `src/http/middleware/admin_api.rs`. Find where `403` is returned for a missing permission.
2. Create an admin with `laravel admin:create`, log in with `curl`, and call `GET /api/admin/examples` with the token.
3. Call the same URL without the header and note the status code.

## Checkpoint

1. Why does the server store a hash of the access token rather than the token itself?
2. What is the difference between `401` and `403` in the admin API?
3. Why does the kill switch not replace the token and permission checks?
