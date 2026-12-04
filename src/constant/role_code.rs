/// Fixed role codes, AromaCare's `App\Constant\RoleCode`.
///
/// `SUPER_ADMIN` may do every admin action, whatever permissions its role row lists (see
/// `crate::actions::admin_auth::has_permission`). Other roles are rows in `roles` with the
/// permissions you give them in `role_permissions`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleCode {
    SuperAdmin,
}

impl RoleCode {
    pub fn code(self) -> &'static str {
        match self {
            Self::SuperAdmin => "SUPER_ADMIN",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::SuperAdmin => "Super admin",
        }
    }
}
