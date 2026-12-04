//! Fixed values shared across layers.
//!
//! AromaCare: `app/Constant` (`SerializedGroup`, `PermissionType`, `RoleCode`).

mod permission_type;
mod role_code;
mod serialized_group;

pub use permission_type::{Ability, Permission, PermissionSection};
pub use role_code::RoleCode;
pub use serialized_group::SerializedGroup;
