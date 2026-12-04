//! Admin user commands. The first admin is created here, on your machine, so no password ever
//! sits in the repository, a seeder, or `.env.example`.

use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::actions::admin_auth;
use crate::models::User;

/// Shortest password `admin:create` / `install` accepts.
pub(crate) const MIN_PASSWORD_LENGTH: usize = 12;

/// Create a super admin for /api/admin (or promote an existing user). Asks for the password.
#[command("admin:create")]
pub async fn create_admin(
    /// Their email address (asked when left out).
    #[arg(long)]
    email: Option<String>,
    /// Their name (asked when left out).
    #[arg(long)]
    name: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    create_super_admin(console, email, name).await
}

/// Interactive first-admin (or promote) flow shared by `admin:create` and `install`.
pub(crate) async fn create_super_admin(
    console: &mut Console,
    email: Option<String>,
    name: Option<String>,
) -> laravel::Result<()> {
    let email = match email {
        Some(email) => email,
        None => console.ask("Email address").required(true).await?,
    }
    .trim()
    .to_lowercase();

    if !email.contains('@') {
        return Err(std::io::Error::other("Enter an email address.").into());
    }

    let existing = User::first_where(User::email.eq(email.as_str())).await?;

    if existing.is_some()
        && !console
            .confirm(format!(
                "{email} already exists. Set a new password and make them a super admin?"
            ))
            .default(false)
            .await?
    {
        return Ok(());
    }

    let name = match (name, &existing) {
        (Some(name), _) => name,
        (None, Some(user)) => user.name.clone(),
        (None, None) => console.ask("Name").required(true).await?,
    };

    let password = console
        .password(format!("Password (at least {MIN_PASSWORD_LENGTH} characters)"))
        .required(true)
        .validate(
            |password: &String| match password.chars().count() >= MIN_PASSWORD_LENGTH {
                true => Ok(()),
                false => Err("Too short."),
            },
        )
        .await?;

    let repeated = console.password("Repeat the password").required(true).await?;

    if password != repeated {
        return Err(std::io::Error::other("The passwords do not match.").into());
    }

    // `create!` / `update!` hash a plain password assigned to a `PasswordHash` field (hashing.md).
    let user = match existing {
        Some(mut user) => {
            update!(user {
                name: &name,
                password: &password
            })
            .await?;
            user
        }
        None => {
            create!(User {
                name: &name,
                email: &email,
                email_verified_at: laravel::now(),
                password: &password,
            })
            .await?
        }
    };

    let user = admin_auth::make_super_admin(user).await?;

    console.success(format!(
        "{} is a super admin. Log in with POST /api/admin/auth/login.",
        user.email
    ));

    Ok(())
}

/// Delete expired admin API tokens.
#[command("admin:prune-tokens")]
pub async fn prune_tokens(console: &mut Console) -> laravel::Result<()> {
    let deleted = admin_auth::prune_expired_tokens().await?;

    console.info(format!("Deleted {deleted} expired token(s)."));

    Ok(())
}
