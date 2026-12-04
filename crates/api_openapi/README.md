# api_openapi (private)

`publish = false`. Builds this app's OpenAPI 3.1 document from API module declarations. It is a
plain Rust library: its only dependency is `serde_json`. It does **not** depend on
`laravel-rust`, its private `laravel-rust-core`, utoipa, or any router.

The app uses it as a path dependency (`api_openapi = { path = "crates/api_openapi" }`). The crate
has its own empty `[workspace]` so the app does not need to become a Cargo workspace; `laravel`
CLI commands, `cargo test`, and `laravel openapi:generate` keep working from the app root.

## Public API

| Item | What |
| --- | --- |
| `Resource::new("examples", "example")` | one resource; `.tag()`, `.key()`, `.side()`, `.operation()`, `.into_module()` |
| `Side::website(prefix, &SCHEMA)` / `Side::admin(prefix, &SCHEMA)` | `.actions(&[Action::…])`, `.list_params()`, `.item_params()`, `.store()`, `.update()`, `.permissions(fn)`, `.note()` |
| `Action` | `Index`, `Show`, `Store`, `Update` (PUT + PATCH), `Destroy`, like `resource!` |
| `Operation::get/post/delete/new(...)` | custom operations: `.summary()`, `.description()`, `.params()`, `.body()`, `.admin(permission)` |
| `Module::new(tag, description).operation(...)` | non-resource areas (ping, version) |
| `Schema`, `Property`, `Group`, `Body`, `Field`, `Param`, `Kind` | static data the app declares once |
| `Method` | all eight OpenAPI path-item methods |
| `PermissionDoc` | `{name, satisfied_by, enforced}`, rendered as `x-permission` |
| `Api { …, modules }` | the app's envelopes, error policy, shared params; `.document()`, `.routes()`, `.operations()`, `.params_of(op)` |
| `Api::common_params` / `Api::common_headers` | parameters every operation accepts (the app's `x-locale`) and response headers every response carries (`Content-Language`); added once per operation, never twice |
| `Envelopes`, `ErrorPolicy`, `ErrorDoc` | how the app wraps success and errors |

## Expansion

| Action | Methods | Path | Success | Body |
| --- | --- | --- | --- | --- |
| Index | GET (+ HEAD) | `{prefix}/{name}` | page envelope, List | – |
| Show | GET (+ HEAD) | `{prefix}/{name}/{param}` | one envelope, Details | – |
| Store | POST | `{prefix}/{name}` | 201, one envelope, Details | `store` |
| Update | PUT, PATCH | `{prefix}/{name}/{param}` | 200, one envelope, Details | `update` |
| Destroy | DELETE | `{prefix}/{name}/{param}` | 200, one envelope, Details | – |

HEAD is added for every GET when `Api::get_answers_head` is true (Laravel for Rust: "A `GET`
route also responds to `HEAD`"); HEAD operations document no bodies. Error responses come from
`ErrorPolicy::rule`, so the crate never invents a status.

Run its own tests with `cargo test --manifest-path crates/api_openapi/Cargo.toml`.
