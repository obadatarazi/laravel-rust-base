//! Email factories, AromaCare's `app/Factories/Email/*EmailFactory`.

mod send_admin_password_reset_email_factory;
mod send_example_created_email_factory;

pub use send_admin_password_reset_email_factory::{AdminPasswordResetEmail, SendAdminPasswordResetEmailFactory};
pub use send_example_created_email_factory::SendExampleCreatedEmailFactory;
