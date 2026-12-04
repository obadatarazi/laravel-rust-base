# Security

This repository is an **API starter**, not an audited security product.

## What to assume

- Admin auth (bearer tokens, refresh rotation, password reset, TOTP 2FA, roles/permissions) is
  real and covered by tests, but **has not been audited**. Read the limits in
  [features/auth/README.md](features/auth/README.md) before any public deploy.
- Leave `ADMIN_API_ENABLED=false` until you intentionally open the admin API.
- Never expose `/docs` or `/openapi.json` on a public host; they list admin routes.
- Never commit `.env`, real passwords, or production `APP_KEY` values. Create admins with
  `laravel install` / `laravel admin:create` only.
- Ship with `APP_DEBUG=false`, HTTPS at the reverse proxy, and a real mailer if you use
  password reset.

## Reporting a vulnerability

If you find a security issue in this starter, open a **private** GitHub security advisory on
[obadatarazi/laravel-rust-base](https://github.com/obadatarazi/laravel-rust-base), or email the
maintainer via the address on the GitHub profile. Please do not open a public issue for
credential-impacting bugs until a fix is available.
