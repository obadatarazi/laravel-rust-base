# error_format — Included (with gaps)

**AromaCare:** `Exceptions\Handler::render` → `{success:false, error}` for every `api/*` error,
translated messages, 5xx hidden.

**Base:** `src/exceptions/mod.rs::register`, installed with `.with_errors(...)` in `src/app.rs`.
Only paths `/api` and `/api/*`; web pages keep Laravel's HTML.

| Error | Body |
| --- | --- |
| Validation (422 body, 400 query) | `{"success":false,"error":"<first message>","errors":{field:[...]}}` |
| Other 4xx | `{"success":false,"error":"<reason phrase>"}` e.g. `Not Found`, `Forbidden` |
| 5xx | `{"success":false,"error":"Server Error"}` (details in logs) |

With `x-locale: ar` the same statuses answer in Arabic (`العنصر غير موجود`, `غير مصرح`, `حدث خطأ من جانبنا…`),
with `Content-Language: ar`.

**Gaps** (also in `docs/05-api-json.md`):
- Custom `abort!(409, "...")` messages are replaced with the reason phrase, because the
  documented `Display` of an error also carries developer context. Use `invalid!` for
  client-facing messages.
- Validation keeps the `errors` map (AromaCare only had `error`).
- Messages follow `x-locale` / `Accept-Language` (`en`, `ar`) through `lang/*.json`. A
  framework message without a `validation.*` key stays English (`features/translations`).

**Remove:** delete the `.with_errors(...)` line to get Laravel's `{ "message": ... }`.
