//! JSON shapes, AromaCare's `app/Http/Resources` (admin) and `Resources/Website`.
//!
//! A resource is a `Serialize` struct with an [`ApiResource`](crate::http::api_base::ApiResource)
//! impl. Keys go out camelCase; columns stay snake_case in the database.

mod admin_user_resource;
mod example_resource;
mod filter_options_resource;
mod permission_resource;
mod system;
pub mod website;

pub use admin_user_resource::{
    AdminTokenResource, AdminUserResource, LogoutResource, PasswordResetRequestedResource, RecoveryCodesResource,
    RoleResource, TwoFactorSetupResource,
};
pub use example_resource::{ExampleResource, ExampleTranslationResource};
pub use filter_options_resource::{FilterOptionsIndexResource, FilterOptionsResource};
pub use permission_resource::{PermissionBySectionResource, PermissionResource, PermissionSectionResource};
pub use system::{LocaleResource, LocalesResource, PingResource, VersionResource};
