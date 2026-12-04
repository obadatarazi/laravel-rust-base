# website_api — Included

**AromaCare:** public controllers (`BrandController` etc.) with `baseIndex($filter, true)` —
published rows only, website resources.

**Base:**
- `GET /api/examples` — published only, `website::ExampleResource` List, same filters as admin.
- `GET /api/examples/{example}` — Details; drafts → 404.
- `GET /api/examples/slug/{example:slug}` — the same by slug.
- Handlers: `src/http/handlers/api/examples.rs`; routes: `website()` in `src/routes/api.rs`.
- Website resources never expose `publish`.
