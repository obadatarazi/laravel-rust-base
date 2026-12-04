use laravel::auth::{Authenticatable, RememberToken};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Role;

/// A user. `is_admin` + `active` decide who may use `/api/admin` at all, and `roles` decide
/// which admin actions they may take (`src/policies/admin.rs`).
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// AromaCare's `type = ADMIN`.
    #[default]
    pub is_admin: bool,
    /// AromaCare's `active`. An inactive admin keeps their roles but is refused.
    #[default]
    pub active: bool,
    /// TOTP secret, encrypted at rest (encryption.md, `Encrypted<String>`). Set during setup;
    /// `two_factor_confirmed_at` is when the user proved a code and 2FA became required at login.
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
    pub two_factor_confirmed_at: Option<Timestamp>,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

impl User {
    pub fn two_factor_enabled(&self) -> bool {
        self.two_factor_confirmed_at.is_some() && self.two_factor_secret.is_some()
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    /// An active admin (no roles yet: attach them, or use `actions::admin_auth::make_super_admin`).
    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
