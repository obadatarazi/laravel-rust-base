# Chapter 12: Routing and Handlers

## You will learn

- How to register routes with `route.get`, `route.post` and friends.
- How handlers receive their inputs through typed **arguments** (extractors).
- How `resource!` creates the standard CRUD routes, and how to link to a route by its handler.

## Routes are a list

A route file is a function that receives a `Router`. In this project, `src/routes/api.rs` holds the routes for `/api`:

```rust,laravel
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/version", version::show);
    route.get("/ping", ping::show);
}
```

Each line pairs a **method**, a **URI** and a **handler**. The router methods are `get`, `post`, `put`, `patch`, `delete` and `options`. A `GET` route also answers `HEAD`.

Closures are allowed for quick pages:

```rust,laravel
route.get("/greeting", async || "Hello World");
```

Real applications point routes at **handlers** in their own modules, which keeps route files short.

## Handlers

A handler is an `async` function in `src/http/handlers/`. Its arguments tell Laravel what it needs:

```rust,laravel
use laravel::prelude::*;

pub async fn show(Params(id): Params<u64>) -> String {
    format!("User {id}")
}
```

`Params<u64>` parses the `{id}` part of the URI into a `u64`. If it does not parse, the request gets a `404` and the handler never runs.

The most common extractors:

| Argument | What it gives you |
| --- | --- |
| A model, such as `Example` | The row named by the route parameter, or a `404` |
| `Authenticated<User>` | The logged-in user, or a redirect for guests |
| `Valid<T>` | The request body, validated into `T` (Chapter 13) |
| `Query<T>` | The query string, parsed into a filter struct |
| `Params<T>` | Route parameters, typed |
| `Inject<T>` | A service from the container |
| `Request`, `Session` | The raw request, or the session on `web` routes |

Two rules to remember:

1. `Valid<T>` and `Request` both read the body, and a body can be read once. Put a body-reading argument **last**.
2. If a handler fails to compile with "this function can't handle requests", add `#[debug_handler]` above it. The compiler then points at the wrong argument.

## Route parameters and models

A parameter in braces becomes a handler argument. When the type is a model, Laravel finds the row for you:

```rust,laravel
route.get("/examples/{example}", examples::show);
```

```rust,laravel
pub async fn show(example: Example) -> Json<ExampleResource> {
    // example was loaded from the database, or the request already got a 404
    todo!()
}
```

Restrict a parameter when you need a particular key. This project routes `GET /api/examples/slug/{example:slug}` so the example is found by its slug. Chapter 14 covers route keys.

## Resource routes

Most resources need the same seven actions: `index`, `create`, `store`, `show`, `edit`, `update`, `destroy`. The `resource!` macro registers those in one line:

```rust,laravel
use laravel::routing::resource;

use crate::http::handlers::api::examples;

resource!(examples::{index, show});
```

This registers only `index` and `show`. Naming the module alone (`resource!(examples)`) registers all the actions it defines. The module name is the route's name, so keep it short and in the plural (`examples`, `categories`).

Attach middleware to some actions only:

```rust,laravel
resource!(categories)
    .middleware_for([Action::Index, Action::Show], can(Ability::Show))
    .middleware_for([Action::Store], can(Ability::Create));
```

## Linking by handler

Hard-coded URLs break when a route moves. Instead, link to the **handler**:

```rust,laravel
let url = route!(examples::show, &example)?; // http://…/api/examples/42
let response = redirect!(examples::show, &example);
```

If you rename or remove the handler, the compiler finds every `route!` and `redirect!` that uses it. That is a safety net you do not get with string URLs.

## Groups, prefixes and middleware

Group routes that share a prefix or middleware. The admin API is the project's real example:

```rust,laravel
route
    .prefix("/admin")
    .middleware(ensure_admin_api_enabled)
    .group(admin::routes);
```

Everything inside `admin::routes` is under `/api/admin` and passes the middleware first. Chapter 15 covers the admin protection in detail.

Use `route.get("/about", …)` for a page with no logic, and `route.view` or `route.inertia` for template-only pages (see the framework's `routing.md`).

## Checking your routes

The routes are the contract of your application, so check them often:

```bash
laravel route:list
laravel route:list -v          # with middleware
laravel route:list --path=examples
```

The project's tests compare `route:list` with the OpenAPI document, so a route that exists but is undocumented fails the build (Chapter 19).

## Try it

1. Add a `GET /api/hello/{name}` route that returns `format!("Hello, {name}")`. Use `Params<String>`.
2. Run `laravel route:list` and find your route.
3. Make the handler take a second argument of type `Query<T>` and watch what changes in the list.

## Checkpoint

1. What does `Params<u64>` do when the URI contains `abc`?
2. Why must `Valid<T>` be the last argument?
3. Why is `route!(examples::show, &example)` safer than writing `/api/examples/42` by hand?
