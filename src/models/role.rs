use laravel::model::{BelongsToMany, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{RolePermission, User};

/// A role, AromaCare's spatie `Role` (`code` = `RoleCode`). Users get roles through `role_user`.
#[model]
pub struct Role {
    pub id: i64,
    pub code: String,
    pub name: String,
    /// System roles such as `SUPER_ADMIN` cannot be deleted or stripped of their meaning.
    #[default]
    pub protected: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub permissions: HasMany<RolePermission>,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Role {
    pub fn is_protected(&self) -> bool {
        self.protected || self.code == crate::constant::RoleCode::SuperAdmin.code()
    }
}
