# auth — Admin bearer tokens (included)

AromaCare: `config/auth.php` `api` guard (Laravel Passport), `AdminAuthController`
(`/api/admin/auth/login`, `logout`, `me/profile`), `AuthService`, `users.type = ADMIN`,
`users.active`, `Route::prefix('/admin')->middleware('auth:api')`.

**Base:** real bearer-token authentication for `/api/admin/*`, built only from documented
Laravel for Rust 0.1.4 APIs. The website API (`/api/*` outside `/api/admin`) stays public, as in
AromaCare.

## How it works

| Piece | File | Laravel for Rust doc |
| --- | --- | --- |
| Admin columns `is_admin`, `active` on `users` | `database/migrations/2026_12_02_000002_*`, `src/models/user.rs` | schema.md "Changing tables", models.md `#[default]` |
| Tokens table (`token` = SHA-256 hex, `expires_at`) | `database/migrations/2026_12_02_000004_*`, `src/models/personal_access_token.rs` | authentication.md "Stateless authentication" (store a hash, not the token) |
| Login: password check | `src/actions/admin_auth.rs::login` | hashing.md `hash::check`, `hash::needs_rehash`; `Password` field type |
| Token value | `laravel::str::random(64)` | strings.md "Random strings and identifiers" |
| Guard reading `Authorization: Bearer` | `src/http/guards.rs` (`AdminTokens`, a `RequestGuard`) | authentication.md "Stateless authentication" |
| Protecting routes | `Authenticate::via::<AdminTokens>()` in `src/routes/api.rs` | authentication.md "Stateless authentication" |
| Signed-in user in handlers | `Authenticated<User>` (`me`), `request.user()` (middleware) | authentication.md "Retrieving the logged-in user" |
| Failed-login throttle | `rate_limit::check/hit/clear` in the login handler, `Throttle` on the route | rate-limiting.md "Counting only some attempts", "Throttling routes" |
| Error statuses | `AuthError` with `#[derive(Status)]` (`src/exceptions/auth.rs`) | errors.md "Errors with their own status" |
| Tests | `acting_as(&user)` skips the guard | authentication.md "Testing" |
| Refresh tokens | `refresh_tokens` table, SHA-256, rotation + family reuse revocation | same token pattern as access tokens |
| Password reset | hashed token in `laravel::cache`, mail queued via `SendAdminPasswordResetEmailFactory` | cache.md, mail.md, passwords.md (properties; `Passwords<User>` is web-only) |
| TOTP secret | `users.two_factor_secret` as `Encrypted<String>` | encryption.md |
| Permission cache | `cache::remember` / `cache::forget` | cache.md |


Why not the session guard (`Auth::attempt`)? The docs say `login`, `attempt`, `logout` and
`update_password` "return a server error" on `api` routes, which have no session. A request guard
is the documented way for an API.

## Endpoints

All of these sit under `/api/admin` and are closed when `ADMIN_API_ENABLED` is not `true`.

| Method | Path | Auth | Answers |
| --- | --- | --- | --- |
| POST | `/api/admin/auth/login` | none | Access + refresh tokens and expiry, or a 2FA challenge (`twoFactorRequired`, `challengeToken`) when 2FA is enabled. 401 wrong email/password (one message); 403 not admin / inactive; 422; 429 |
| POST | `/api/admin/auth/refresh` | refresh token in the body | New access + refresh pair. The previous refresh token is marked replaced. Reusing a replaced or revoked refresh token revokes the family and returns 401 |
| POST | `/api/admin/auth/password/forgot` | none | Always the same 200 (`sent: true`, no token in the body). If an active admin has that email, a reset message is queued. Throttled |
| POST | `/api/admin/auth/password/reset` | none | New 12+ character password (confirmed) + the email token. Sets the password and revokes every session. 422 if the token is invalid |
| POST | `/api/admin/auth/two-factor/challenge` | challenge token in the body | Finish login with a TOTP or an unused recovery code. Issues access + refresh |
| GET | `/api/admin/auth/me` | bearer | The admin, role codes, permissions, `twoFactorEnabled` |
| POST | `/api/admin/auth/logout` | bearer | Revokes this access token and its refresh token |
| POST | `/api/admin/auth/logout-everywhere` | bearer | Revokes every access token, refresh token, and login challenge for this user |
| POST | `/api/admin/auth/password` | bearer | Current password + new 12+ character password (confirmed). Revokes every session; the client must log in again |
| POST | `/api/admin/auth/two-factor/setup` | bearer | Secret, `otpauth://` URI, and recovery codes (once). Add the URI in an authenticator app (no QR endpoint). 2FA is not required at login until confirm |
| POST | `/api/admin/auth/two-factor/confirm` | bearer | A valid TOTP from the pending secret. After this, login issues a challenge |
| POST | `/api/admin/auth/two-factor/disable` | bearer | Password + TOTP or recovery code. Clears 2FA |
| POST | `/api/admin/auth/two-factor/recovery-codes` | bearer | Password required. New recovery codes; old unused ones are invalidated |
| GET/POST/PUT/DELETE | `/api/admin/roles` and `/api/admin/roles/{role}/permissions` | bearer + `PERMISSION_*_ROLE` (or `MANAGE_ROLE`) | List/create/update/delete roles, attach/detach/replace permissions. Also `GET /api/admin/roles/export` and `POST /api/admin/roles/bulk-delete`. `SUPER_ADMIN` and other `protected` roles cannot be deleted or have their code changed; bulk-delete refuses the whole request if any found role is protected. `SUPER_ADMIN` still grants every permission in code |
| GET/POST/PUT/DELETE | `/api/admin/users` and role assignment | bearer + `PERMISSION_*_USER` (or `MANAGE_USER`) | List/create/update/delete admin users (create is not public self-registration). Also `GET /api/admin/users/export` and `POST /api/admin/users/bulk-delete`. The last active super admin cannot be demoted, deactivated, deleted, or stripped of `SUPER_ADMIN`; bulk-delete refuses if the set would remove every remaining active super admin |
| GET | `/api/admin/permissions` and `/api/admin/permissions/by-section` | bearer + `PERMISSION_LIST` | Catalog of known permission names (`Permission::all()`, defined in code — not a table). List and list-by-section only; there is no permission create, update, or delete |

Filter types: `GET /api/admin/options/roles`, `GET /api/admin/options/users`, and `GET /api/admin/options/permissions`.

A browser form at `GET /reset-password/{token}` posts to the reset API (the token is also in the email link).

Every other `/api/admin/*` route: bearer token (401 without), active admin (403), then a
permission (403); see `features/permissions`.

| Situation | Status | `error` (en) |
| --- | --- | --- |
| no / unknown / revoked / expired access token | 401 | `Unauthenticated.` |
| wrong email or password | 401 | `These credentials do not match our records.` |
| invalid refresh or 2FA challenge token | 401 | `This token is invalid or has expired.` |
| invalid TOTP or recovery code | 401 | `The two-factor code is invalid.` |
| user is not an admin | 403 | `Only admin users may use the admin API.` |
| admin is inactive | 403 | `This admin account is inactive.` |
| missing permission | 403 | `You do not have permission to do this.` |
| `ADMIN_API_ENABLED` is not `true` | 403 | `Forbidden` |
| current password is wrong; reset token is bad; role is protected; last super admin | 422 | see `auth.current_password`, `auth.reset_token`, `auth.protected_role`, `auth.last_super_admin` |
| too many failed logins or reset attempts | 429 | `Too Many Requests` (+ `Retry-After`) |

All follow `x-locale` (`lang/{en,ar}.json`, `auth.*`). Technical terms stay in Latin script in the Arabic copy.

## `ADMIN_API_ENABLED`

Still there, still `false` in `.env.example`: a kill switch that closes every admin route
(login included) with 403. It is **not** the protection any more; with it on, the token, admin
and permission checks above still apply. Turn it on in your own `.env` to use the admin API.

## First admin (no password in the repo)

On a fresh clone, prefer the install wizard (APP_KEY → migrate → admin credentials):

```sh
laravel install
# or with flags: laravel install --email you@example.com --name "Your Name"
```

It asks to generate `APP_KEY` when empty, runs migrations, can set `ADMIN_API_ENABLED=true`,
then prompts for email / name / password (hidden, at least 12 characters, twice). Same admin
creation path as:

```sh
laravel migrate
laravel admin:create --email you@example.com --name "Your Name"
```

Either path creates the user (or, after you confirm, resets the password of an existing one),
sets `is_admin` + `active`, and gives the `SUPER_ADMIN` role. Nothing is seeded with a password;
the scaffold's `Test User` from `laravel db:seed` is not an admin.

```sh
TOKEN=$(curl -s -X POST http://127.0.0.1:8010/api/admin/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"you@example.com","password":"<your password>"}' | jq -r .data.token)
curl -s http://127.0.0.1:8010/api/admin/examples -H "authorization: Bearer $TOKEN"
curl -s -X POST http://127.0.0.1:8010/api/admin/auth/logout -H "authorization: Bearer $TOKEN"
```

## Limits (read before deploying)

This is a documented, tested foundation, **not** an audited security product. Do not claim it is
production-ready or “secure enough to charge for.”

- **Access tokens are short-lived** (`ADMIN_ACCESS_TOKEN_TTL_MINUTES`, default 15 minutes).
  Refresh tokens last longer (`ADMIN_REFRESH_TOKEN_TTL_MINUTES`, default 14 days) and rotate on
  each use. Reuse of a replaced or revoked refresh token revokes that family. The older
  `ADMIN_TOKEN_TTL_MINUTES` name is no longer read. `admin:prune-tokens` (daily in the scheduler)
  deletes expired access tokens, refresh tokens, and login challenges.
- Tokens are opaque random strings, not JWTs, stored as SHA-256 hashes. They are checked against
  the database on every request. There are still no per-token abilities/scopes.
- **Password reset** queues mail through the app's email factory (`MAIL_MAILER`). The default is
  `log`: the rendered email, including the reset URL and token, is written to the application
  log so you can finish the flow in development. The API success body never includes the raw
  token. Production needs a real mailer (`smtp`, SES, Resend, …) and `APP_URL` set to the public
  HTTPS origin used in the email link. 0.1.4's `Passwords<User>` helper is documented for **web**
  routes, so this API implements the same properties itself (hashed token, short TTL, single use,
  same response if the email is unknown).
- **2FA** is optional TOTP (`totp-rs` at the app level) plus hashed, single-use recovery codes.
  There is no QR image endpoint; paste the `otpauth://` URI into an authenticator app. Secrets are
  stored with `Encrypted<String>` (encryption.md).
- **Permission snapshots** are cached with `laravel::cache` (`admin-auth:perms:{user_id}`, 5
  minutes) and forgotten when roles or permissions change. Use a shared store (`CACHE_STORE=database`
  in `.env.example`). The `memory` store is per process and resets on restart.
- **Login throttle** is still 5 failures per email+IP per minute, then 429 `Retry-After`. It uses
  the same cache store; it is only as reliable as that store.
- **HTTPS is the server's job.** This app does not terminate TLS and does not invent middleware
  that “adds HTTPS.” Set `APP_URL=https://…` in production (password-reset links and other URLs
  generated outside a request use it). Put a reverse proxy in front and, when that proxy is
  trusted, call `middleware.trust_proxies([...])` as middleware.md / deployment.md describe. The
  starter does not enable `trust_proxies("*")` by default.
- **`/docs` and `/openapi.json`:** open in `local` and `testing` when `DOCS_TOKEN` is unset (the
  friend path). Outside those environments they stay off unless `DOCS_ENABLED=true` **and**
  `DOCS_TOKEN` is set; then send `x-docs-token` or open `/docs/unlock` (sets an HttpOnly cookie).
  Swagger's Authorize button is for trying APIs, not for protecting the page. **Do not expose
  `/docs` or `/openapi.json` on a public server** even with a token — prefer leaving them disabled
  or blocking them at the reverse proxy.
- Admin user creation is `POST /api/admin/users` (authorized) or `laravel admin:create` (hidden
  12+ character password, twice). There is no public self-registration.
- Web (Inertia) pages use the scaffold's session guard, which is unrelated to the admin API.

## Remove

Drop the `auth` routes and the `Authenticate::via(..)` group in `src/routes/api.rs`,
`src/http/guards.rs`, `src/actions/admin_auth.rs`, `src/exceptions/auth.rs`, `src/console/admin.rs`,
the three migrations and models. You would then have an open admin API: remove it too.
