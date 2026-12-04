# 00 · Overview

## What this project is

A Laravel for Rust 0.1.4 application created with `laravel new laravel-rust-base --rust`,
switched to SQLite, and extended with the backend pattern used in AromaCare (Laravel PHP 13):

- **Thin handlers** (AromaCare controllers) that only read typed input, call one action, and wrap
  the result.
- **Validated request structs** (FormRequests) with rules on fields.
- **Query filter structs** (QueryFilter classes) with an allow-listed sort and a 200-row cap.
- **Actions** (Services) that hold the domain work.
- **Resources** with **List / Details** groups (JsonResource + `SerializedGroup`).
- **One JSON envelope** for success and errors (ApiResponser + Exceptions\Handler).
- **Website API vs admin API** under `/api/...` and `/api/admin/...`.
- **Permission prefix per resource** (`PermissionType` + `appendGeneralPermissions()`).
- **Swagger / OpenAPI built from modules** (L5-Swagger `#[OA]` + `Docs/Schemas` +
  `Parameters.php`): one docs module per API area in `src/http/handlers/api/openapi`, a generator,
  `/openapi.json`, Swagger UI at `/docs`, and tests that fail when routes and docs drift.
- **Email factories** (`EmailFactoryInterface` + `Factories/Email`).

## What it is not

- Not a port of AromaCare. No products, orders, payments, WhatsApp, Cloudflare, PII, etc.
- Not production ready. Admin login (bearer tokens) and permissions are real and tested, but
  admin auth includes refresh tokens, password reset, 2FA, logout everywhere, and role management (`features/auth`). It is not an audited security product.
- Not a PHP clone. Where PHP Laravel's way does not exist in Laravel for Rust, the Rust way is
  used and the difference is written down (see [06-aromacare-map.md](06-aromacare-map.md)).

## Ground rules this base follows

1. Only APIs documented for `laravel-rust` 0.1.4 (bundled docs under the crate's `docs/` folder).
2. No extra crates beyond the scaffold's.
3. No private `laravel-rust-core` internals, no `utoipa` in the router. The OpenAPI spec is built
   by the app's own code from its docs modules; Swagger UI is a static, vendored page.
4. Every Rust file is declared in `src/lib.rs` or its parent `mod.rs` (Rust silently skips
   undeclared files).
5. `[lib] name = "app"` stays, because tests import `app::...`.

## The one example: `examples`

`Example { id, title, slug, description, publish, created_at, updated_at }` goes through every
layer: migration → model + factory → filter → requests → actions → resources (admin + website) →
handlers (website, admin, export, bulk delete) → routes with permissions → docs schema →
docs module (OpenAPI operations) → tests. Copy it for each new resource.
