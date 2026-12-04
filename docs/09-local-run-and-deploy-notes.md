# 09 · Local run and deploy notes

## Local

```sh
cp .env.example .env              # first time only
npm install                       # first time only
laravel install                   # APP_KEY, migrate, first admin (no admin seeder)
laravel dev                       # Rust server + Vite at http://127.0.0.1:8000
```

Only the API, no Vite:

```sh
cargo run                         # 127.0.0.1:8000
SERVER_PORT=8010 cargo run        # another port if 8000 is busy (e.g. another trial app)
```

Admin API locally: `laravel install` (or `laravel admin:create --email you@example.com --name "You"`)
asks for a password and can set `ADMIN_API_ENABLED=true` in `.env`; restart after changing
`.env`, then `POST /api/admin/auth/login`.

Reset the database: `laravel migrate:fresh`. SQLite file: `storage/app/database.sqlite`
(git-ignored).

Inspect routes: `laravel route:list`. All commands: `laravel list`.

API docs: http://127.0.0.1:8000/docs (Swagger UI) reading http://127.0.0.1:8000/openapi.json,
both built from `src/http/handlers/api/openapi` at runtime. `laravel openapi:generate` writes the same
document to `docs/openapi.json` for clients and review. The docs show the admin API too. Keep
`/docs` and `/openapi.json` off any public server. In `local` / `testing` they are open when
`DOCS_TOKEN` is unset; elsewhere they stay off unless `DOCS_ENABLED=true` and `DOCS_TOKEN` is set
(`/docs/unlock` or `x-docs-token`). Prefer leaving them disabled or blocking them at the reverse
proxy even then. Swagger's Authorize button does not protect the page.

## Deploying (notes only; do not deploy this base as is)

This base is **not** ready for any server:

- admin auth now includes refresh tokens, password reset, 2FA, logout everywhere, change
  password, role/user APIs, and a docs gate, but **nobody has audited it** (`features/auth`
  "Limits"). Do not treat this starter as production-ready;
- `/docs` and `/openapi.json` can still be opened in local/testing; do not expose them publicly;
- `APP_DEBUG=true` in `.env.example`;
- HTTPS is the reverse proxy's job (`APP_URL=https://…`, `middleware.trust_proxies` when you
  terminate TLS in front of the app — see middleware.md / deployment.md).

It is unrelated to AromaCare's production (Laravel PHP on its own servers). Do not put it on
those servers, CloudPanel, or Hostinger.

When a project built from this base is ready, the Laravel for Rust deployment guide
(`deployment.md` in the crate docs) describes the shape:

1. `cargo build --release` produces one binary; `npm run build` produces `public/build/`.
2. Run the binary from the project directory (or set `APP_BASE_PATH`), with `APP_ENV=production`,
   `APP_DEBUG=false`, a real `APP_KEY`, and a production database.
3. It listens on `127.0.0.1:8000` by default (`SERVER_HOST`, `SERVER_PORT` change that). Put a
   reverse proxy (nginx, Caddy) in front for TLS and the public port, and trust it as the
   middleware guide's "Trusting proxies" section explains.
4. Run `laravel migrate` (or the binary with `migrate`) on each deploy.
5. Run a queue worker (`queue:work`) and the scheduler (`schedule:work`) as separate processes if
   you use queues or schedules.
6. Before any of this: HTTPS only at the reverse proxy, `APP_DEBUG=false`, `/docs` left disabled
   or blocked, reviewed token TTLs (`ADMIN_ACCESS_TOKEN_TTL_MINUTES`,
   `ADMIN_REFRESH_TOKEN_TTL_MINUTES`), a real mailer for password reset, `CACHE_STORE` that
   login throttle and permission cache can share, the scheduler running (`admin:prune-tokens`),
   and the auth limits in `features/auth` accepted. Create the first admin on the server with
   `admin:create`.
