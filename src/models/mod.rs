//! Database models, AromaCare's `app/Models`. One file per model, with its factory.

mod auth_challenge;
mod example;
mod example_translation;
mod personal_access_token;
mod refresh_token;
mod role;
mod role_permission;
mod two_factor_recovery_code;
mod user;

pub use auth_challenge::AuthChallenge;
pub use example::{Example, ExampleFactory};
pub use example_translation::ExampleTranslation;
pub use personal_access_token::PersonalAccessToken;
pub use refresh_token::RefreshToken;
pub use role::Role;
pub use role_permission::RolePermission;
pub use two_factor_recovery_code::TwoFactorRecoveryCode;
pub use user::{User, UserFactory};
