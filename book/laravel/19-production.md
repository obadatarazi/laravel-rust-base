# Chapter 19: From Project to Production

## You will learn

- How to check that your code, documentation and tests agree before release.
- How to build for production and what must be configured on the server.
- What to review before you put a real user's data into the system.

## The release gate

Before anything ships, run the same checks CI runs:

```bash
scripts/check.sh
```

The script runs, in order:

1. `cargo fmt --check`: formatting is consistent.
2. `cargo clippy -- -D warnings`: the linter's warnings are errors.
3. The OpenAPI crate's own tests.
4. `cargo test`: the application's feature tests, including the documentation tests that compare the OpenAPI document with the real routes.
5. `laravel openapi:generate --check`: the committed `docs/openapi.json` is exactly what the code generates.

If step 5 fails, do not hand-edit the JSON. Run `laravel openapi:generate`, then review the diff, because the diff is the change your API consumers will see.

## Production settings

Before deploying, check that:

- `APP_ENV` is `production`;
- `APP_DEBUG` is `false`;
- `APP_KEY` is set and kept secret (it encrypts cookies and sessions; rotating it needs the framework's key-rotation steps);
- `ADMIN_API_ENABLED` is `true` only where the admin API should be reachable;
- the database is the same engine you developed against (PostgreSQL, MySQL or SQLite), with a backup plan.

Secrets live in the server's environment or a secret store, not in Git. The `.env` file is for local development.

## Build and run

The framework's `installation.md` gives the production steps:

```bash
npm run build
cargo run --release
```

Build the frontend assets first, stop the Vite development server, and run the release binary. If you use Inertia server-side rendering, build with `npm run build:ssr` and run the SSR process beside the application.

`laravel` commands can run on the server too. Run migrations as a deliberate step, not as a side effect of starting the app:

```bash
laravel migrate
```

Migrations are forward-only, so take a database backup before each one that changes existing data.

## Workers

Queue workers are separate processes:

```bash
laravel queue:work
```

Run them under a process manager such as systemd or Supervisor. Restart them after every deploy so they load the new code. A job that is stuck or failing should be visible in `failed_jobs`, not silently lost.

## Health checks

The project exposes a health route at `/up`, configured in `src/app.rs`. Point your load balancer or uptime monitor at it. The framework's `features/health` README in the project describes what it checks.

## Logging and errors

Errors on `/api/*` become the JSON envelope. Do not return internal error details to clients: log them on the server with `tracing`, and return a short message. The framework's `logging.md` and `tracing.md` guides explain levels and output.

## Security review

The project's own documentation says its auth is **real but not audited**. Before you launch with real users, work through this list:

| Area | Question to answer |
| --- | --- |
| Login | Are failed attempts throttled per account and per IP? (`features/auth/README.md`, "Limits") |
| Tokens | Are access and refresh tokens long-lived? Who can revoke them? |
| Passwords | Is the reset link single-use and short-lived? |
| 2FA | What happens when a user loses the device? Are recovery codes stored hashed? |
| Permissions | Does every admin action have a test that a user without the permission gets `403`? |
| Input | Does every request struct declare who may submit it, and are sort columns allow-listed? |
| Data | Are personal fields hidden from API responses (`assert_json_missing_path`)? |
| Dependencies | Do you run `cargo audit` or an equivalent before each release? |

Have someone other than the author review the answers. Security depends on process as much as code.

## Release notes

Publish user-visible changes only. Explain what the user can now do or what no longer works. Keep internals, refactors and incident details out of public notes, and put them in the team's own log.

## Monitoring

After release, watch three things: error rate, latency of the slowest endpoints, and the length of the job queue. A rising queue usually means a stuck or slow worker. The framework's `tracing.md` shows how to export traces.

## Try it

1. Run `scripts/check.sh` on your category resource from Chapter 18. Fix anything it reports.
2. Write your own list of five things to verify before your first real user signs up.
3. Set `APP_DEBUG=false` locally and check that an error response no longer shows internal details.

## Checkpoint

1. What is the difference between `cargo test` and `scripts/check.sh`?
2. Why should you back up the database before running a forward-only migration?
3. Why is "the code is tested" not the same as "the system is secure"?
