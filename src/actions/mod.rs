//! Domain operations, AromaCare's `app/Services/*Service`.
//!
//! AromaCare services are classes that extend `BaseService` and get CRUD from it. Laravel for
//! Rust's container guide says stateless domain logic should be plain `async fn`s rather than
//! empty structs registered as singletons, and its skill puts them in `src/actions/`. So each
//! resource gets one module of functions here (`actions::examples::create`, ...).
//!
//! There is no generic `BaseService<M>`: Laravel for Rust 0.1.x documents no trait that spans
//! every model, so a generic CRUD service would depend on undocumented internals. The generic
//! parts that do not need one live in `crate::http::api_base` and `crate::http::query_filter`.
//! Copy `examples.rs` for a new resource; it is short on purpose.
//!
//! Put things that hold configuration, clients, or shared state (an upload client, a payment
//! gateway) in `src/services/` with `#[singleton]`, as the container guide describes.

pub mod admin_auth;
pub mod email;
pub mod examples;
pub mod uploads;
