# query_filters — Included

**AromaCare:** `QueryFilter` base + `XFilter` per resource (`$validationArray`, `$searchColumns`,
one method per filter key), `limit` capped at 200.

**Base:**
- `src/http/query_filter/mod.rs`: `MAX_PAGE_LIMIT = 200`, `DEFAULT_PAGE_LIMIT = 10`,
  `Direction { Asc, Desc }`, `trait QueryFilter` with `limit()` (clamps 1..=200) and `direction()`.
- `src/http/query_filter/example_filter.rs`: `#[laravel::query] ExampleFilter { search, publish, sort, direction, limit }`
  and `ExampleSort { Id, CreatedAt, Title }`. `apply(query)` adds search (title or description
  contains), publish, ordering, and the `id DESC` tie-breaker.
- Handlers take `Query(filter): Query<ExampleFilter>`; `paginate(filter.limit())` reads `?page`.

**Behaviour:** values that don't parse (e.g. `sort=password`, `limit=abc`) are dropped, not 422.
A `limit` above 200 is served at 200. A search longer than 100 chars fails its `#[validate]` rule and is dropped too (Laravel's lenient query input, `validation.md` "Filters that ignore bad values"). Only fields without `Option`/`#[default]` would give a 400; this filter has none.


**Options API** (AromaCare `OptionController` at `/api/options/...`):
- Source of truth: a `FilterCatalog` on each filter (see `ExampleFilter::CATALOG` and
  `src/http/query_filter/catalog.rs`).
- `GET /api/options` lists catalog URLs. `GET /api/options/examples` (public) and
  `GET /api/admin/options/examples` (bearer + show permission) return every filter's `type`,
  allowed values, defaults, `usedOn` (list/export), and `searchColumns`. `x-locale` is a header
  on the catalog, not a query filter.
- OpenAPI list/export query parameters are generated from the same catalog
  (`parameters::query_params`). Docs tests fail if they drift.
- There is no HTTP `QUERY` method: Laravel for Rust 0.1.4 does not document or register it.
