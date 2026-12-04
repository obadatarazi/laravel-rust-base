//! Resource schemas and request bodies, AromaCare's `app/Http/Docs/Schemas` and FormRequests.
//! Declared once per struct; the generator collects whatever operations use.

mod admin_auth;
mod example;
mod options;
mod pagination;
mod permission;
mod system;

pub use admin_auth::{
    ADMIN_TOKEN, ADMIN_USER, ASSIGN_ROLES, CHANGE_PASSWORD, CONFIRM_TWO_FACTOR, DISABLE_TWO_FACTOR, FORGOT_PASSWORD,
    LOGIN, LOGOUT, PASSWORD_RESET_REQUESTED, RECOVERY_CODES, REFRESH, REGENERATE_RECOVERY, RESET_PASSWORD, ROLE,
    ROLE_PERMISSION, STORE_ADMIN_USER, STORE_ROLE, SYNC_ROLE_PERMISSIONS, TWO_FACTOR_CHALLENGE, TWO_FACTOR_SETUP,
    UPDATE_ADMIN_USER, UPDATE_ROLE,
};
pub use example::{EXAMPLE, STORE_EXAMPLE, UPDATE_EXAMPLE, WEBSITE_EXAMPLE};
pub use options::{FILTER_OPTIONS, OPTIONS_INDEX};
pub use pagination::{BULK_DELETE, BULK_DELETE_RESULT, PAGINATION};
pub use permission::{PERMISSION, PERMISSION_BY_SECTION};
pub use system::{LOCALES, PING, VERSION};
