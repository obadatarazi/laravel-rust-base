//! First-time setup: APP_KEY, migrations, and the first super admin — no admin seeder.

use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use laravel::config::app::Environment;
use laravel::console::{Console, command};
use laravel::crypt::Encrypter;

use crate::console::admin;
use crate::models::User;

/// Prepare a fresh checkout: APP_KEY, migrate, first super admin (no password in the repo).
///
/// Typical first run after `cp .env.example .env` and `npm install`:
///
/// ```sh
/// laravel install
/// ```
///
/// Asks to generate `APP_KEY` when empty, runs migrations, optionally turns on
/// `ADMIN_API_ENABLED`, then prompts for the first admin email, name, and password.
#[command("install")]
pub async fn install(
    /// Their email address (asked when left out).
    #[arg(long)]
    email: Option<String>,
    /// Their name (asked when left out).
    #[arg(long)]
    name: Option<String>,
    /// Do not change `.env` (APP_KEY / ADMIN_API_ENABLED). Useful in tests.
    #[arg(long)]
    skip_env: bool,
    /// Do not run `migrate`. Useful in tests (the test app already migrated).
    #[arg(long)]
    skip_migrate: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let testing = matches!(laravel::config().app.env, Environment::Testing);
    let skip_env = skip_env || testing;
    let skip_migrate = skip_migrate || testing;

    console.info("First-time install for this application.");

    if !skip_env {
        ensure_env_file(console)?;
        ensure_app_key(console).await?;
        ensure_admin_api_enabled(console).await?;
    } else if laravel::config().app.key.as_ref().is_none_or(|key| key.is_empty()) {
        console.warn("APP_KEY is empty. Run `laravel key:generate` before serving the app.");
    } else {
        console.info("APP_KEY is set.");
    }

    if !skip_migrate {
        run_migrate(console).await?;
    } else {
        console.info("Skipping migrations.");
    }

    let admin_count = User::query().filter(User::is_admin.eq(true)).count().await?;

    if admin_count > 0
        && !console
            .confirm(format!("There are already {admin_count} admin(s). Create another?"))
            .default(false)
            .await?
    {
        console.info("Install finished. Start the app with `laravel dev` or `cargo run`.");
        return Ok(());
    }

    admin::create_super_admin(console, email, name).await?;

    console
        .success("Install finished. Start with `laravel dev` (or `cargo run`). Log in at POST /api/admin/auth/login.");

    Ok(())
}

async fn ensure_app_key(console: &mut Console) -> laravel::Result<()> {
    let path = env_path();
    let contents = std::fs::read_to_string(&path).map_err(std::io::Error::other)?;

    if dotenv_value(&contents, "APP_KEY").is_some_and(|key| !key.is_empty()) {
        console.info("APP_KEY is already set.");
        return Ok(());
    }

    if !console
        .confirm("APP_KEY is empty. Generate one now?")
        .default(true)
        .await?
    {
        console.warn("Skipped APP_KEY. Run `laravel key:generate` before serving.");
        return Ok(());
    }

    let key = Encrypter::generate_key(laravel::config().app.cipher);
    let updated = set_dotenv_var(&contents, "APP_KEY", &key);
    std::fs::write(&path, updated).map_err(std::io::Error::other)?;
    console.success("Application key set.");

    Ok(())
}

async fn ensure_admin_api_enabled(console: &mut Console) -> laravel::Result<()> {
    let path = env_path();
    let contents = std::fs::read_to_string(&path).map_err(std::io::Error::other)?;

    if dotenv_value(&contents, "ADMIN_API_ENABLED")
        .is_some_and(|value| matches!(value.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
    {
        console.info("ADMIN_API_ENABLED is already true.");
        return Ok(());
    }

    if !console
        .confirm("Turn on ADMIN_API_ENABLED so /api/admin can be used?")
        .default(true)
        .await?
    {
        console.warn("Left ADMIN_API_ENABLED off. Set it to true in `.env` when you need the admin API.");
        return Ok(());
    }

    let updated = set_dotenv_var(&contents, "ADMIN_API_ENABLED", "true");
    std::fs::write(&path, updated).map_err(std::io::Error::other)?;
    console.success("ADMIN_API_ENABLED=true written to `.env` (restart the server to pick it up).");

    Ok(())
}

async fn run_migrate(console: &mut Console) -> laravel::Result<()> {
    if !console.confirm("Run database migrations now?").default(true).await? {
        console.warn("Skipped migrate. Run `laravel migrate` before creating an admin.");
        return Ok(());
    }

    console.info("Running migrations…");

    let exe = std::env::current_exe().map_err(std::io::Error::other)?;
    let status = ProcessCommand::new(&exe)
        .arg("migrate")
        .arg("--force")
        .status()
        .map_err(std::io::Error::other)?;

    if !status.success() {
        return Err(std::io::Error::other(format!(
            "`migrate` failed with status {status}. Fix the database settings in `.env` and retry."
        ))
        .into());
    }

    console.success("Migrations complete.");
    Ok(())
}

fn ensure_env_file(console: &mut Console) -> laravel::Result<()> {
    let path = env_path();
    if path.exists() {
        return Ok(());
    }

    let example = Path::new(".env.example");
    if !example.exists() {
        return Err(std::io::Error::other("No `.env` or `.env.example`. Create `.env` before running install.").into());
    }

    std::fs::copy(example, &path).map_err(std::io::Error::other)?;
    console.success("Created `.env` from `.env.example`.");
    Ok(())
}

fn env_path() -> PathBuf {
    PathBuf::from(".env")
}

fn dotenv_value<'a>(contents: &'a str, key: &str) -> Option<&'a str> {
    for line in contents.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            continue;
        }
        let trimmed = trimmed.strip_prefix("export ").unwrap_or(trimmed).trim_start();
        let Some(rest) = trimmed.strip_prefix(key) else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        let value = rest.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
            .unwrap_or(value);
        return Some(value);
    }
    None
}

fn set_dotenv_var(contents: &str, key: &str, value: &str) -> String {
    let line = format!("{key}={value}");
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let had_trailing_newline = contents.ends_with('\n');

    if contents.lines().any(|existing| line_assigns(existing, key)) {
        let mut out = contents
            .lines()
            .map(|existing| {
                if line_assigns(existing, key) {
                    line.as_str()
                } else {
                    existing
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        if had_trailing_newline {
            out.push('\n');
        }
        out
    } else if contents.is_empty() {
        format!("{line}\n")
    } else if had_trailing_newline {
        format!("{contents}{line}\n")
    } else {
        format!("{contents}\n{line}\n")
    }
}

fn line_assigns(line: &str, key: &str) -> bool {
    let trimmed = line.trim_start();
    let trimmed = trimmed.strip_prefix("export ").unwrap_or(trimmed).trim_start();
    trimmed
        .strip_prefix(key)
        .is_some_and(|rest| rest.trim_start().starts_with('='))
}

#[cfg(test)]
mod env_helpers {
    use super::{dotenv_value, set_dotenv_var};

    #[test]
    fn reads_and_sets_app_key() {
        let before = "APP_NAME=Laravel\nAPP_KEY=\nAPP_ENV=local\n";
        assert_eq!(dotenv_value(before, "APP_KEY"), Some(""));

        let after = set_dotenv_var(before, "APP_KEY", "base64:new");
        assert_eq!(after, "APP_NAME=Laravel\nAPP_KEY=base64:new\nAPP_ENV=local\n");
        assert_eq!(dotenv_value(&after, "APP_KEY"), Some("base64:new"));
    }

    #[test]
    fn appends_missing_keys() {
        let after = set_dotenv_var("APP_NAME=Laravel\n", "ADMIN_API_ENABLED", "true");
        assert_eq!(after, "APP_NAME=Laravel\nADMIN_API_ENABLED=true\n");
    }
}
