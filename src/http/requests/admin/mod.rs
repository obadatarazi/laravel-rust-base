//! Admin API bodies, AromaCare's `app/Http/Requests/Admin`.

mod admin_user_request;
mod bulk_delete_request;
mod change_password_request;
mod example_request;
mod forgot_password_request;
mod login_request;
mod refresh_request;
mod reset_password_request;
mod role_request;
mod two_factor_request;

pub use admin_user_request::{AssignRolesRequest, StoreAdminUserRequest, UpdateAdminUserRequest};
pub use bulk_delete_request::BulkDeleteRequest;
pub use change_password_request::ChangePasswordRequest;
pub use example_request::{ExampleTranslationInput, StoreExampleRequest, UpdateExampleRequest};
pub use forgot_password_request::ForgotPasswordRequest;
pub use login_request::LoginRequest;
pub use refresh_request::RefreshRequest;
pub use reset_password_request::ResetPasswordRequest;
pub use role_request::{RolePermissionRequest, StoreRoleRequest, SyncRolePermissionsRequest, UpdateRoleRequest};
pub use two_factor_request::{
    ConfirmTwoFactorRequest, DisableTwoFactorRequest, RegenerateRecoveryCodesRequest, TwoFactorChallengeRequest,
};
