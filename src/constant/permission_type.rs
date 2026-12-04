/// The area a permission belongs to, AromaCare's `PermissionType::getSection()` (for example
/// `BRAND`). Add one variant per admin resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionSection {
    Example,
    Role,
    User,
    /// AromaCare's `PermissionType::PermissionList`. Not a CRUD section: it only gates the
    /// permissions catalog (`GET /api/admin/permissions`).
    PermissionList,
}

impl PermissionSection {
    /// Every CRUD section, for listing section+ability permissions (`Permission::all`).
    pub const ALL: [Self; 3] = [Self::Example, Self::Role, Self::User];

    /// Every section a permission name can belong to, including `PERMISSION_LIST`.
    pub const WITH_LIST: [Self; 4] = [Self::Example, Self::Role, Self::User, Self::PermissionList];

    pub const CODES: &'static [&'static str] = &["EXAMPLE", "ROLE", "USER", "PERMISSION_LIST"];

    pub fn code(self) -> &'static str {
        match self {
            Self::Example => "EXAMPLE",
            Self::Role => "ROLE",
            Self::User => "USER",
            Self::PermissionList => "PERMISSION_LIST",
        }
    }
}

/// What a caller wants to do inside a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ability {
    Manage,
    Show,
    Create,
    Update,
    Delete,
}

impl Ability {
    pub const ALL: [Self; 5] = [Self::Manage, Self::Show, Self::Create, Self::Update, Self::Delete];
}

/// One permission, such as `PERMISSION_CREATE_EXAMPLE`, named like AromaCare's permission strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Permission {
    pub section: PermissionSection,
    pub ability: Ability,
}

impl Permission {
    /// AromaCare's `PermissionType::PermissionList` (`PERMISSION_LIST`).
    pub const LIST: Self = Self {
        section: PermissionSection::PermissionList,
        ability: Ability::Show,
    };

    pub const fn new(section: PermissionSection, ability: Ability) -> Self {
        Self { section, ability }
    }

    pub fn name(self) -> String {
        if matches!(self.section, PermissionSection::PermissionList) {
            return "PERMISSION_LIST".to_owned();
        }

        let section = self.section.code();

        match self.ability {
            Ability::Manage => format!("MANAGE_{section}"),
            Ability::Show => format!("PERMISSION_SHOW_{section}"),
            Ability::Create => format!("PERMISSION_CREATE_{section}"),
            Ability::Update => format!("PERMISSION_UPDATE_{section}"),
            Ability::Delete => format!("PERMISSION_DELETE_{section}"),
        }
    }

    /// Every permission name the app knows, AromaCare's `PermissionType::getAllPermissions()`.
    pub fn all() -> Vec<String> {
        let mut names: Vec<String> = PermissionSection::ALL
            .into_iter()
            .flat_map(|section| Ability::ALL.map(|ability| Self::new(section, ability).name()))
            .collect();
        names.push(Self::LIST.name());
        names
    }

    /// The permissions that satisfy this one, the same `permission:A|B|C` lists AromaCare's
    /// `ApiController::appendGeneralPermissions()` builds: MANAGE always counts, and reading is
    /// allowed to anyone who may change or delete.
    pub fn satisfied_by(self) -> Vec<String> {
        if matches!(self.section, PermissionSection::PermissionList) {
            return vec![Self::LIST.name()];
        }

        let manage = Self::new(self.section, Ability::Manage).name();

        let mut names = vec![manage];

        match self.ability {
            Ability::Manage => {}
            Ability::Show => {
                for ability in [Ability::Show, Ability::Update, Ability::Delete] {
                    names.push(Self::new(self.section, ability).name());
                }
            }
            ability => names.push(Self::new(self.section, ability).name()),
        }

        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_aromacare_strings() {
        let create = Permission::new(PermissionSection::Example, Ability::Create);

        assert_eq!(create.name(), "PERMISSION_CREATE_EXAMPLE");
        assert_eq!(create.satisfied_by(), ["MANAGE_EXAMPLE", "PERMISSION_CREATE_EXAMPLE"]);
    }

    #[test]
    fn show_is_satisfied_by_any_reading_or_writing_permission() {
        let show = Permission::new(PermissionSection::Example, Ability::Show);

        assert_eq!(show.satisfied_by().len(), 4);
    }

    #[test]
    fn all_lists_every_section_and_ability() {
        assert_eq!(
            Permission::all().len(),
            PermissionSection::ALL.len() * Ability::ALL.len() + 1
        );
        assert!(Permission::all().contains(&"MANAGE_EXAMPLE".to_owned()));
        assert!(Permission::all().contains(&"PERMISSION_LIST".to_owned()));
        assert_eq!(Permission::LIST.name(), "PERMISSION_LIST");
        assert_eq!(Permission::LIST.satisfied_by(), ["PERMISSION_LIST"]);
    }
}
