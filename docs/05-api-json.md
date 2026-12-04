# 05 · API JSON

All API responses are JSON. Keys are camelCase. Unicode and `/` are not escaped (serde_json's
default; the same output as AromaCare's `JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES`).

## Success: one record

`api_base::ok(data)` → 200, `api_base::created(data)` → 201.

```json
{
  "success": true,
  "message": null,
  "data": { "id": 1, "title": "First Example", "slug": "first-example", "publish": true,
            "description": "Some text",
            "createdAt": "2026-12-02T13:43:20.23096Z", "updatedAt": "2026-12-02T13:43:20.23096Z" }
}
```

`ApiResponse::new(data).with_message("Saved")` sets `message`.

## Success: list

`api_base::paginated(paginator, SerializedGroup::List)` → 200.

```json
{
  "success": true,
  "statusCode": 200,
  "pagination": {
    "page": 1, "limit": 10, "pages": 1, "totalItems": 1,
    "items": [ { "id": 1, "title": "First Example", "slug": "first-example",
                 "createdAt": "…", "updatedAt": "…" } ]
  }
}
```

- `page` comes from `?page=` (read by `paginate`), `limit` from `?limit=`, default 10, max 200.
  A larger `limit` is served at 200, not refused. `pages = ceil(totalItems / limit)`.

## Success: bulk delete

```json
{ "success": true, "message": null,
  "data": { "deletedCount": 1, "deletedIds": [2], "notFoundIds": [999] } }
```

## Success: delete

Returns the deleted record in the one-record envelope (AromaCare `baseDestroy`).

## Export

`GET /api/admin/examples/export` → `text/csv`, `content-disposition: attachment;
filename="examples-YYYYMMDD-HHMMSS.csv"` (UTC).

## Errors (any `/api/*` route)

Rendered by `src/exceptions/mod.rs`, registered with `with_errors` in `src/app.rs`.

| Case | Status | Body |
| --- | --- | --- |
| Validation failure on a body (`Valid<T>`) | 422 | `{"success":false,"error":"The title field is required.","errors":{"title":["The title field is required."]}}` |
| Invalid required query param (`Query<T>`) | 400 | same shape as 422 |
| Not found (unknown route, missing model, draft on website) | 404 | `{"success":false,"error":"Not Found"}` |
| Admin API disabled | 403 | `{"success":false,"error":"Forbidden"}` |
| Any 4xx | 4xx | `{"success":false,"error":"<HTTP reason phrase>"}` |
| Any 5xx | 5xx | `{"success":false,"error":"Server Error"}`; details only in logs |

`error` for validation is the first message, plus "(and N more errors)" when there are more, which
is how Laravel words it.

**Language.** All of these follow the request's `x-locale` header (then `Accept-Language`, then
`en`), and the response carries `Content-Language`. With `x-locale: ar`: 404 is
`{"success":false,"error":"العنصر غير موجود"}`, 403 is `غير مصرح`, a missing title is
`حقل العنوان مطلوب.`, and the summary suffix is ` (وخطأ واحد آخر)`. English text is unchanged from
before. Strings: `lang/en.json`, `lang/ar.json`; details in `features/translations`.

### Differences from AromaCare (known gaps)

1. **Validation adds `errors`.** AromaCare returns only `{success:false, error}` for 422. The
   base keeps the field map too, because clients need it. Remove `.with_errors(...)` in
   `src/exceptions/mod.rs` to match AromaCare exactly.
2. **4xx messages are the HTTP reason phrase.** AromaCare returns its own translated messages,
   and `abort(409, "Name taken")` would show "Name taken". Here a custom 4xx message from
   `abort!` is replaced with the reason phrase ("Conflict"). Reason: the only documented way to
   read an error's message (`Display` on `laravel::Error`) also prints developer context that the
   framework deliberately hides from clients. For a client-facing message, return a
   validation error with `invalid!(field => "message")`, which keeps the message (use a key such
   as `invalid!(field => "validation.unique")` to have it translated).
3. **Translations cover the API's own messages only.** A framework rule without a
   `.message("validation.…")` key stays English. See `features/translations`.
4. **Web routes** (`/`, `/up`) keep Laravel's HTML pages, as AromaCare keeps Laravel's for web.

### Laravel's defaults, if you remove `with_errors`

`{ "message": "Not Found" }` for errors and `{ "message": "...", "errors": {...} }` for 422.
