# health — Included

**AromaCare:** Laravel's `/up` health route; no extra ping.

**Base:**
- `GET /up` — Laravel health page (`.health("/up")` in `src/app.rs`). 200 when the app booted.
  Not shown by `route:list`, still served.
- `GET /api/ping` — `src/http/handlers/api/ping.rs`, `src/http/resources/system.rs`.
  `{"success":true,"message":null,"data":{"status":"ok","app":"<APP_NAME>","framework":"laravel-rust","laravelVersion":"0.1.4"}}`
- `GET /api/version` — scaffold route, raw `{"laravel":"0.1.4"}` (kept outside the envelope;
  delete it in `src/routes/api.rs` if you don't want it).

Neither checks the database. Add a DB query to `ping` if you need a readiness check.

**Tests:** `tests/api.rs`. **Remove:** delete the routes and `ping.rs` / `version.rs`.
