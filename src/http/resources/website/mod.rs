//! Website (public) JSON shapes, AromaCare's `app/Http/Resources/Website`.
//!
//! Website resources never expose admin-only fields such as `publish`.

mod example_resource;

pub use example_resource::ExampleResource;
