# translations: Included (en + ar)

**AromaCare:** `SetLocale` middleware reads the `X-Locale` header (`en`/`ar`, anything else
ignored, default and fallback `en`), `lang/{en,ar}/*.php` for messages, and Astrotomic
Translatable models with `<model>_translations` tables.

**Base:** the same idea, with the app's own small translator, because Laravel for Rust 0.1.4 has
no translation system (its docs only show reading `accept-language` with `request.header(..)`
and storing request values in the context). Everything below uses documented APIs only:
`request.header`, `laravel::context::add/get`, `#[middleware]` + `middleware.api(..)`,
`Response::with_header`, the `Errors` builder, validation `.message(..)`/`invalid`/`allowed_keys`,
`#[has_many]` + `load`/`with(.. .query(..))`/`exists_where`, and `db::transaction`.

## How a request gets its language

1. `x-locale` header (any case, trimmed; `ar-SY` counts as `ar`).
2. `Accept-Language`, highest `q` first (`fr-FR,ar;q=0.8` is `ar`; `q=0` is never picked).
3. `Locale::DEFAULT` = `en`.

Unsupported values are skipped, like AromaCare. There is no `?locale=` query parameter.
Every `/api` response carries `Content-Language: <code>`.

| Piece | Where |
| --- | --- |
| Supported languages, default, fallback, parsing | `src/i18n/mod.rs` (`Locale`) |
| Strings, `:placeholder` replacement, fallback to `en` then to the key | `src/i18n/catalog.rs`, `lang/en.json`, `lang/ar.json` (compiled in with `include_str!`) |
| Validation keys → sentences | `src/i18n/validation.rs` |
| Middleware: resolve, `context::add("locale")`, `Content-Language` | `src/http/middleware/locale.rs`, registered with `middleware.api(..)` in `src/app.rs` |
| Errors and 422s in the request's language | `src/exceptions/mod.rs` (reads the header itself, so unknown `/api` URLs are translated too) |
| `GET /api/locales` | `src/http/handlers/api/locales.rs` |
| Translated model | `examples` + `example_translations` (`src/models/example_translation.rs`, migration `2026_12_02_000001_…`) |
| OpenAPI | `x-locale` header on **every** operation via `Api::common_params`, `Content-Language` on every response via `Api::common_headers` (`src/http/docs/parameters.rs`) |
| Tests | `tests/i18n.rs` (end to end), unit tests in `src/i18n/*`, `every_operation_documents_the_language_header_and_content_language` in `tests/docs.rs` |

## Messages

`trans("errors.not_found")` uses the current request's language; `trans_in(Locale::Ar, key, &[("attribute", "…")])`
picks one. Error responses use `errors.<reason>`: English values are exactly the HTTP reason
phrases the API always sent (`Not Found`, `Forbidden`, `Server Error`), so English clients see no
change. Every 5xx is `errors.server_error`.

Validation: Laravel's built-in rule messages are English and fixed. The validation guide lets a
rule carry its own message and fills placeholders such as `:max` / `:values` into it, so request
structs use a **key** as the message, with rule values after `|`:

```rust
#[validate(
    required.message("validation.required"),
    max_length(255).message("validation.max_length|max=:max"),
)]
pub title: String,
```

Laravel turns that into `validation.max_length|max=255`; the error renderer looks the key up in
the request's language and fills `:attribute` from `attributes.<field>` (`title` → `العنوان`).
The `error` summary is the first message plus ` (and N more errors)`, translated, exactly like
Laravel's own summary.

## Translated content (the example resource)

- `examples.title` / `description` hold the **default language** (`en`). Other languages are rows
  in `example_translations (example_id, locale, title, description)`, unique per example and
  language, deleted with the example (`cascade_on_delete`).
- **Website** (`/api/examples…`): loads only the request's language
  (`with(Example::translations.query(..))`), shows its `title`/`description`, falls back to the
  base column per field (a translation without a description borrows the English one), and adds
  `"locale"` = the language `title` is in, so a client can tell a fallback happened.
- **Admin**: base columns plus `translations: { "ar": { "title", "description" } }` on Details,
  whatever `x-locale` says. Store accepts `translations`; Update replaces each language sent,
  removes it on `null`, and keeps languages left out. Example + translations are written in one
  `db::transaction`.
- `search` matches the base columns **and** every translation (`exists_where`).
- Demo data: `laravel db:seed examples` (also called by the default seeder) creates two published
  examples with Arabic translations. It can run again safely.

## Make your own resource translated

1. Migration `create_thing_translations_table`: `foreign_id("thing_id").constrained().cascade_on_delete()`,
   `string("locale").length(10)`, your text columns, `unique(["thing_id", "locale"])`.
2. `ThingTranslation` model; `#[has_many] pub translations: HasMany<ThingTranslation>` on `Thing`;
   copy `Example::translation` / `Example::localized`.
3. Requests: `#[fill(skip)] #[serde(default)] #[validate(invalid = "validation.object", allowed_keys("ar").message("validation.translation_locale|values=:values"))]`
   `translations: BTreeMap<String, ThingTranslationInput>` (Update: `Option<ThingTranslationInput>` values).
4. Action: `i18n::translation_locales("translations", input.translations.keys())?`, then save in
   `db::transaction` (copy `save_translation` in `src/actions/examples.rs`).
5. Website handler: load `translations` filtered to `i18n::current()`; website resource reads
   `localized(i18n::current())`. Admin handler: `load` all translations.
6. Docs: `translations` as `Kind::Object` in the schema and bodies. `x-locale` is already on
   every operation.
7. Tests: copy the cases in `tests/i18n.rs`.

## Add a language

1. `src/i18n/mod.rs`: add the variant to `Locale`, `ALL`, `CODES`, `code()` and `source()`.
2. `lang/<code>.json` with every key of `lang/en.json` (and the same `:placeholders`).
3. Add the code to each `allowed_keys(..)` in your requests (`tests/i18n.rs` checks every
   translatable language is accepted).
4. `laravel openapi:generate`, then `scripts/check.sh`. `cargo test` fails while a key or
   placeholder is missing.

## Limits (not done, and why)

- **Framework messages without a key stay English.** Laravel for Rust has no locale for its
  built-in messages, so a rule without `.message("validation.…")`, a type error without
  `invalid = "…"`, or a message you write yourself is sent as is. Every rule in this base has a key.
- **No translator for HTML pages, mail, or Inertia props.** Only `/api` uses the language. `i18n::trans` works
  anywhere inside a request, but the welcome page and the example email are English.
- **No `?locale=` parameter, no per-user saved language.** Add one in `i18n::resolve` if you
  need it (for example from the session, as the session guide shows with `settings.locale`).
- **Sorting by `title` uses the default-language column**, not the translation. AromaCare sorts
  translated columns with a correlated subquery; the 0.1.4 query docs don't show ordering by a
  related row's column, so it isn't invented here.
- **CSV export is the default language only.**
- **`Vary: X-Locale, Accept-Language` is not set.** `with_header` replaces a header, and the docs
  show no way to append to `Vary` without touching other middleware's value. Add it if you put a
  cache in front of the API.
- **Default language is a constant** (`Locale::DEFAULT`), not an env var, because the base
  columns' language must not change under existing data.
- **Unknown JSON fields are still ignored, not rejected** (AromaCare rejects some through
  FormRequest rules). The validation guide only documents `allowed_keys` for map fields, which
  `translations` uses; there is no documented "reject unknown fields" for whole bodies.

## Remove

Delete `src/i18n/`, `lang/`, `src/http/middleware/locale.rs` (+ its `mod`/`use` and the
`middleware.api(..)` block in `src/app.rs`), `src/http/handlers/api/locales.rs` and its route,
the `localized` calls in `src/exceptions/mod.rs` (go back to `status.canonical_reason()`), the
translation model, migration, seeder rows, request fields and resource fields, `COMMON` /
`COMMON_HEADERS` in `src/http/docs/parameters.rs`, and `tests/i18n.rs`. Then
`laravel openapi:generate`.
