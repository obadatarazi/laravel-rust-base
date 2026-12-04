use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The admin API. See `features/auth/README.md`.
#[derive(Debug, Clone, Section)]
pub struct AdminApi {
    /// Kill switch: `/api/admin` answers only when `true`. Bearer auth and permissions apply on
    /// top; this is not the protection.
    #[env("ADMIN_API_ENABLED", default = false)]
    pub enabled: bool,
    /// How long an access token stays valid. Default 15 minutes; use the refresh token to get a
    /// new pair. Replaces the old one-day `ADMIN_TOKEN_TTL_MINUTES` default.
    #[env("ADMIN_ACCESS_TOKEN_TTL_MINUTES", default = 15)]
    pub access_token_ttl_minutes: u64,
    /// How long a refresh token stays valid. Default 14 days.
    #[env("ADMIN_REFRESH_TOKEN_TTL_MINUTES", default = 20160)]
    pub refresh_token_ttl_minutes: u64,
    /// How long a 2FA login challenge stays valid. Default 5 minutes.
    #[env("ADMIN_CHALLENGE_TTL_MINUTES", default = 5)]
    pub challenge_ttl_minutes: u64,
    /// How long a password-reset token stays valid. Default 60 minutes (passwords.md).
    #[env("ADMIN_PASSWORD_RESET_TTL_MINUTES", default = 60)]
    pub password_reset_ttl_minutes: u64,
}

/// Who gets notification emails, such as "a new example was created". Unset sends nothing.
#[derive(Debug, Clone, Section)]
pub struct Notifications {
    #[env("ADMIN_NOTIFICATION_EMAIL")]
    pub admin_email: Option<String>,
}

/// `/docs` and `/openapi.json`. See `features/openapi/README.md`.
#[derive(Debug, Clone, Section)]
pub struct Docs {
    /// When `true`, serve docs even outside `local` / `testing` — only if [`Docs::token`] is also
    /// set. When unset, docs are served only in `local` and `testing`.
    #[env("DOCS_ENABLED")]
    pub enabled: Option<bool>,
    /// Shared secret for the docs gate. When set, `/docs` and `/openapi.json` require this value
    /// as the `x-docs-token` header, or a cookie from `POST /docs/unlock`. Leave empty for the
    /// local friend path (no secret in `local` / `testing`). Never enable docs in production
    /// without a token.
    #[env("DOCS_TOKEN")]
    pub token: Option<String>,
}
