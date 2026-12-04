//! `laravel openapi:generate`: write the spec built from `src/http/handlers/api/openapi` to a file.
//! AromaCare equivalent: `php artisan l5-swagger:generate`.

use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::http::docs::openapi;

/// Write the OpenAPI document built from src/http/handlers/api/openapi to a file.
#[command("openapi:generate")]
pub async fn generate(
    /// Where to write it, relative to the directory you run the command from.
    #[arg(long, default_value = "docs/openapi.json")]
    output: PathBuf,
    /// Don't write; exit with status 1 when the file is missing or out of date (for CI).
    #[arg(long)]
    check: bool,
    console: &mut Console,
) -> u8 {
    let json = openapi::to_pretty_json();
    let shown = output.display().to_string();

    if check {
        let current = tokio::fs::read_to_string(&output).await.unwrap_or_default();

        if current == json {
            console.success(format!("{shown} is up to date."));
            return 0;
        }

        console.error(format!("{shown} is out of date. Run `laravel openapi:generate`."));
        return 1;
    }

    if let Some(parent) = output.parent().filter(|parent| !parent.as_os_str().is_empty())
        && let Err(error) = tokio::fs::create_dir_all(parent).await
    {
        console.error(format!("Could not create {}: {error}", parent.display()));
        return 1;
    }

    if let Err(error) = tokio::fs::write(&output, json).await {
        console.error(format!("Could not write {shown}: {error}"));
        return 1;
    }

    console.success(format!("Wrote {shown}."));
    0
}
