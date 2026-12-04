# csv_export — Included

**AromaCare:** `baseExport()` + `CsvExportService` — same filters as the list, columns from the
schema, `<name>-<date>.csv`.

**Base:**
- `src/http/api_base/csv.rs`: `Csv::new(headers)`, `push(row)`, `download("examples")` →
  `Download` named `examples-YYYYMMDD-HHMMSS.csv`. Escapes `,` `"` and newlines. Unit-tested.
- `src/actions/examples.rs::export(&filter)`: same filter as the admin list, all rows (no paging).
- `src/http/handlers/api/admin/example_exports.rs::show`: picks columns, builds the CSV.
- Route `GET /api/admin/examples/export` (Show permission).

**Differences:** columns are written by hand per resource; the whole file is built in memory.
For big tables use `Download::try_stream` (`responses.md`).

**Remove:** delete the route, the handler, and `csv.rs`.
