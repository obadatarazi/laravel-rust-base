//! Mailables, AromaCare's `app/Mail`. Views live in `resources/views/mail/`.

mod admin_password_reset;
mod example_created;

pub use admin_password_reset::AdminPasswordReset;
pub use example_created::ExampleCreated;
