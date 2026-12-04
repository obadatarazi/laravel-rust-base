# 08 · Testing

```sh
scripts/check.sh           # everything CI runs: fmt, clippy -D warnings, crate + app tests, spec --check
cargo test                 # all app tests
cargo test examples        # tests whose name contains "examples"
cargo test --test i18n     # only the language tests
cargo clippy --all-targets -- -D warnings
cargo test --manifest-path crates/api_openapi/Cargo.toml
```

`.cargo/config.toml` puts build output in a shared folder (`~/.cargo/build/laravel-rust`, the
scaffold default). If you test a **second copy** of this project with the same package name, its
test binaries can replace this copy's, and tests may then read the other copy's `.env`. Give each
copy its own `[package] name`, or `touch src/testing.rs` to rebuild.

Tests run on **SQLite** here (the scaffold docs mention PostgreSQL because the default app uses it).
`src/testing.rs` turns on `refresh_database`, so every test gets its own fresh database and runs
in parallel.

`src/testing.rs` also forces `ADMIN_API_ENABLED=false`, so tests behave the same whatever your local
`.env` says; admin tests open the switch with `with_env` and sign in with `acting_as` (below).

## What is covered

| File | Covers |
| --- | --- |
| `tests/api.rs` | `/api/version`, `/api/ping` envelope, unknown route → error envelope, `/up` |
| `tests/examples.rs` | website list (published only, list shape), website details by id and slug, drafts 404, limit cap 200, admin closed by default, admin create/update/delete, 422 envelope, filters + sort + search, bulk delete result, CSV export, notification email via factory (`mail::fake`) |
| `tests/i18n.rs` | `x-locale` beats `Accept-Language` beats `en`; unsupported values ignored; `Content-Language`; Arabic 404/403/405 (also unknown routes); Arabic 422 messages and summary; website examples in Arabic with per-field fallback and `locale`; search over translations; admin create/replace/remove translations; bad language keys rejected; cascade delete; bilingual demo seeder runs twice |
| `tests/admin_auth.rs` | login success (token shown once, only its hash stored, email case-insensitive), wrong password / unknown email → same 401, non-admin and inactive → 403, no/bad/expired token → 401, logout revokes one token, admin rights removed → 403, permissions per action (none, show-only, delete-implies-show, MANAGE, other section), Arabic auth errors, failed-login throttle + `Retry-After`, kill switch, `install` / `admin:create` (hidden password prompts, mismatch fails), `admin:prune-tokens` |
| `tests/docs.rs` | OpenAPI contract (23 tests): `x-locale` on every operation and `Content-Language` on every response; methods per path == `laravel route:list --json` (HEAD and PUT/PATCH included); one operation per method; HEAD documents no body; admin area/permission == route middleware; query params == `ExampleFilter` fields; body fields == what validation reads (live); every documented error body == the live renderer output (400, 403, 404, 405 + `Allow`, 413, 422); every operation lists exactly its errors; schemas == real JSON; `$ref`s resolve; `docs/openapi.json` fresh; `/openapi.json` + `/docs` served; `openapi:generate` + `--check` |
| `crates/api_openapi` | its own unit tests: resource expansion, HEAD rule, envelopes, common params/headers (`cargo test --manifest-path crates/api_openapi/Cargo.toml`) |
| `tests/welcome.rs` | scaffold welcome page |
| unit tests in `src/` | permission names, CSV escaping, bulk-delete result; `src/i18n`: locale parsing, `Accept-Language` weights, every `lang` file has every key and placeholder, validation key translation |

## Patterns

- Admin tests use a per-test app with the switch open, and a signed-in admin:

  ```rust
  fn admin_app() -> Application {
      app::testing::configure().with_env("ADMIN_API_ENABLED", "true").create()
  }

  #[laravel::test(app = admin_app)]
  async fn something(app: Application) -> laravel::Result<()> {
      let admin = app::testing::super_admin().await?;              // every permission
      let reader = app::testing::admin_with(&["PERMISSION_SHOW_EXAMPLE"]).await?;

      app.get("/api/admin/examples").acting_as(&admin).await.assert_ok();
      app.post("/api/admin/examples").acting_as(&reader).json(json!({})).await.assert_forbidden();
      Ok(())
  }
  ```

  `acting_as` skips the bearer guard (authentication.md "Testing"); to test the real token, log
  in and send `.header("authorization", format!("Bearer {token}"))` as `tests/admin_auth.rs` does.

- Create rows with factories: `Example::factory().create().await?`,
  `Example::factory().draft().create().await?`,
  `create!(Example::factory() { title: "Fixed" }).await?`.
- JSON: `assert_json` (partial), `assert_exact_json`, `assert_json_path`,
  `assert_json_missing_path`.
- Validation: `.assert_unprocessable().assert_invalid(&["title"])`.
- Language: `app.get(uri).header("x-locale", "ar").await.assert_header("content-language", "ar")`.
- Database: `app.assert_database_missing("examples", json!({ "id": id })).await`.
- Mail: `let mail = laravel::mail::fake(); …; mail.assert_sent::<ExampleCreated>();`

When you add a resource, copy `tests/examples.rs`, and add its filter/sort/schema lines to `tests/docs.rs` (see `docs/03-adding-a-resource.md` step 10).
