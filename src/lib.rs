//! Laravel for Rust base project. Read `README.md` and `docs/` first.
//!
//! Every module below must be declared here or in its parent `mod.rs`; Rust silently skips
//! files that are not declared.

pub mod actions;
mod app;
pub mod config;
mod console;
pub mod constant;
pub mod contracts;
pub mod events;
mod exceptions;
pub mod factories;
pub mod http;
pub mod i18n;
pub mod listeners;
pub mod mail;
pub mod models;
pub mod policies;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
