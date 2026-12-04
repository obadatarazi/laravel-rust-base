//! Authorization policies (Laravel for Rust authorization.md). AromaCare enforces admin access
//! with spatie's `permission:` middleware; here the same check is a policy ability that the
//! `ensure_permission` middleware calls with `user.can(..)`.

mod admin;

pub use admin::AdminPolicy;
