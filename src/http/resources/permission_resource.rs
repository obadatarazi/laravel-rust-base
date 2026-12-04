use serde::Serialize;

use crate::constant::{Ability, Permission, PermissionSection};

/// One known permission, AromaCare's `PermissionResource` (`name` plus the section it belongs to).
/// There is no permission table, so there is no numeric `id`; `name` is the key.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionResource {
    pub name: String,
    pub section: String,
    pub ability: String,
    pub description: String,
}

impl PermissionResource {
    pub fn from_permission(permission: Permission) -> Self {
        let name = permission.name();
        let ability = match permission.section {
            PermissionSection::PermissionList => "list".to_owned(),
            _ => ability_name(permission.ability).to_owned(),
        };

        Self {
            description: name.replace('_', " "),
            name,
            section: permission.section.code().to_owned(),
            ability,
        }
    }
}

/// Permissions grouped by section, AromaCare's `GET /api/admin/role/by-section`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionSectionResource {
    pub section: String,
    pub permissions: Vec<PermissionResource>,
}

/// Envelope for `GET /api/admin/permissions/by-section`.
#[derive(Clone, Debug, Serialize)]
pub struct PermissionBySectionResource {
    pub sections: Vec<PermissionSectionResource>,
}

impl PermissionBySectionResource {
    pub fn new(sections: Vec<PermissionSectionResource>) -> Self {
        Self { sections }
    }
}

fn ability_name(ability: Ability) -> &'static str {
    match ability {
        Ability::Manage => "manage",
        Ability::Show => "show",
        Ability::Create => "create",
        Ability::Update => "update",
        Ability::Delete => "delete",
    }
}
