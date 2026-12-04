# admin_api — `/api/admin` (included)

AromaCare: `Route::prefix('/admin')->middleware('auth:api')`, `app/Http/Controllers/Api/Admin`.

**Base:** the admin side of `examples` (index, show, store, update, destroy, export,
bulk delete) plus `/api/admin/auth/{login,me,logout}`, registered in `src/routes/api.rs`.

Middleware, in order:

1. `ensure_admin_api_enabled`: `ADMIN_API_ENABLED` (`src/config/services.rs::AdminApi`, default
   `false`). Off → 403 `Forbidden` for every admin route, login included. A kill switch, not the
   protection.
2. `Authenticate::via::<AdminTokens>()`: bearer token, 401 without (`features/auth`). Not on login.
3. `ensure_admin_user`: active admin, 403 otherwise.
4. `ensure_permission(..)` per action, 403 otherwise (`features/permissions`).

Turn it on locally: `ADMIN_API_ENABLED=true` in `.env`, restart, create an admin with
`laravel admin:create`, log in. `.env.example` keeps it `false` so a fresh clone exposes no
admin route at all.
