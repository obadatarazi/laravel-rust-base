use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::catalog::{self, FilterCatalog, FilterField, FilterLocation, FilterTarget, FilterType};
use super::{Direction, QueryFilter};
use crate::constant::{Ability, Permission, PermissionSection};
use crate::http::resources::{PermissionResource, PermissionSectionResource};

/// `GET /api/admin/permissions` filters, AromaCare's `PermissionFilter`.
///
/// Permissions are defined in code (`Permission::all`), not a table, so this catalog is applied
/// in memory.
#[laravel::query]
#[derive(Debug, Serialize)]
pub struct PermissionFilter {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[validate(max_length(100))]
    pub section: Option<String>,
    pub sort: Option<PermissionSort>,
    pub direction: Option<Direction>,
    #[validate(min_value(1))]
    pub limit: Option<u64>,
    /// `paginate` reads `?page=` for model queries; this in-memory list reads it here.
    #[validate(min_value(1))]
    pub page: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PermissionSort {
    Name,
    Section,
}

impl PermissionSort {
    pub const COLUMNS: &'static [&'static str] = &["name", "section"];
    pub const DEFAULT: &'static str = "name";
}

impl QueryFilter for PermissionFilter {
    fn requested_limit(&self) -> Option<u64> {
        self.limit
    }

    fn requested_direction(&self) -> Option<Direction> {
        self.direction
    }
}

impl PermissionFilter {
    pub const SEARCH_COLUMNS: &'static [&'static str] = &["name", "section"];

    pub const FIELDS: &'static [FilterField] = &[
        catalog::PAGE,
        catalog::LIMIT,
        catalog::sort(PermissionSort::COLUMNS, PermissionSort::DEFAULT),
        catalog::DIRECTION,
        catalog::search(Self::SEARCH_COLUMNS),
        FilterField {
            name: "section",
            location: FilterLocation::Query,
            typ: FilterType::Enum,
            description: "Filter: only permissions in this section (EXAMPLE, ROLE, USER, or PERMISSION_LIST).",
            example: "USER",
            required: false,
            default: None,
            minimum: None,
            maximum: None,
            max_length: None,
            values: Some(PermissionSection::CODES),
            search_columns: None,
            used_on: &[FilterTarget::List],
            on_website: false,
            on_admin: true,
        },
    ];

    pub const CATALOG: FilterCatalog = FilterCatalog {
        resource: "permissions",
        website_list: "",
        admin_list: "/api/admin/permissions",
        export: None,
        fields: Self::FIELDS,
    };

    pub fn page(&self) -> u64 {
        self.page.unwrap_or(1).max(1)
    }

    /// Every known permission, filtered, sorted, and sliced to one page.
    pub fn paginate(&self) -> (u64, u64, u64, Vec<PermissionResource>) {
        let mut items = self.filtered();
        self.sort_items(&mut items);

        let total = items.len() as u64;
        let limit = self.limit();
        let page = self.page();
        let start = ((page - 1) * limit) as usize;
        let slice = if start >= items.len() {
            Vec::new()
        } else {
            let end = (start + limit as usize).min(items.len());
            items[start..end].to_vec()
        };

        (page, limit, total, slice)
    }

    /// AromaCare's `GET /api/admin/role/by-section`: permissions grouped by section, for role forms.
    pub fn by_section() -> Vec<PermissionSectionResource> {
        PermissionSection::WITH_LIST
            .into_iter()
            .map(|section| PermissionSectionResource {
                section: section.code().to_owned(),
                permissions: catalog_items()
                    .into_iter()
                    .filter(|item| item.section == section.code())
                    .collect(),
            })
            .collect()
    }

    fn filtered(&self) -> Vec<PermissionResource> {
        catalog_items()
            .into_iter()
            .filter(|item| {
                if let Some(section) = self.section.as_deref()
                    && !item.section.eq_ignore_ascii_case(section.trim())
                {
                    return false;
                }
                if let Some(term) = self.search.as_deref() {
                    let term = term.to_ascii_lowercase();
                    if !item.name.to_ascii_lowercase().contains(&term)
                        && !item.section.to_ascii_lowercase().contains(&term)
                    {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    fn sort_items(&self, items: &mut [PermissionResource]) {
        let descending = self.direction() == Direction::Desc;
        match self.sort.unwrap_or(PermissionSort::Name) {
            PermissionSort::Name => items.sort_by(|a, b| a.name.cmp(&b.name)),
            PermissionSort::Section => items.sort_by(|a, b| a.section.cmp(&b.section).then(a.name.cmp(&b.name))),
        }
        if descending {
            items.reverse();
        }
    }
}

fn catalog_items() -> Vec<PermissionResource> {
    let mut items: Vec<PermissionResource> = PermissionSection::ALL
        .into_iter()
        .flat_map(|section| {
            Ability::ALL.map(|ability| PermissionResource::from_permission(Permission::new(section, ability)))
        })
        .collect();
    items.push(PermissionResource::from_permission(Permission::LIST));
    items
}
