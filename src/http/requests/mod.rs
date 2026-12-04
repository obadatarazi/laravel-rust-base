//! Validated request bodies, AromaCare's `app/Http/Requests` (FormRequests).
//!
//! Each body is a `#[laravel::input]` struct taken by the handler as `Valid<T>` (always the last
//! argument). Rules sit on the fields. `fills = Model` limits which columns the body may write,
//! which replaces Eloquent's `$fillable`. `#[serde(rename_all = "camelCase")]` accepts the
//! camelCase keys AromaCare's `CustomFormRequest` converts by hand.
//!
//! Folders mirror AromaCare: `admin/` for the admin API. Add `api/` when the website API gets a
//! body of its own (for example a contact form).

pub mod admin;
