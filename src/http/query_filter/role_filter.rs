use laravel::db::Builder;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::catalog::{self, FilterCatalog, FilterField, FilterLocation, FilterTarget, FilterType};
use super::{Direction, QueryFilter};
use crate::models::Role;

#[laravel::query]
#[derive(Debug, Serialize)]
pub struct RoleFilter {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[validate(max_length(100))]
    pub code: Option<String>,
    pub sort: Option<RoleSort>,
    pub direction: Option<Direction>,
    #[validate(min_value(1))]
    pub limit: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RoleSort {
    Id,
    Code,
    Name,
    CreatedAt,
}

impl RoleSort {
    pub const COLUMNS: &'static [&'static str] = &["id", "code", "name", "created_at"];
    pub const DEFAULT: &'static str = "id";
}

impl QueryFilter for RoleFilter {
    fn requested_limit(&self) -> Option<u64> {
        self.limit
    }

    fn requested_direction(&self) -> Option<Direction> {
        self.direction
    }
}

impl RoleFilter {
    pub const SEARCH_COLUMNS: &'static [&'static str] = &["code", "name"];

    pub const FIELDS: &'static [FilterField] = &[
        catalog::PAGE,
        catalog::LIMIT,
        catalog::sort(RoleSort::COLUMNS, RoleSort::DEFAULT),
        catalog::DIRECTION,
        catalog::search(Self::SEARCH_COLUMNS),
        FilterField {
            name: "code",
            location: FilterLocation::Query,
            typ: FilterType::String,
            description: "Filter: exact role code, case-insensitive (stored uppercase). AromaCare's `code` filter.",
            example: "EDITOR",
            required: false,
            default: None,
            minimum: None,
            maximum: None,
            max_length: Some(100),
            values: None,
            search_columns: None,
            used_on: &[FilterTarget::List, FilterTarget::Export],
            on_website: false,
            on_admin: true,
        },
    ];

    pub const CATALOG: FilterCatalog = FilterCatalog {
        resource: "roles",
        website_list: "",
        admin_list: "/api/admin/roles",
        export: Some("/api/admin/roles/export"),
        fields: Self::FIELDS,
    };

    pub fn apply(&self, query: Builder<Role>) -> Builder<Role> {
        let query = query.filter(
            self.search
                .as_ref()
                .map(|term| Role::code.contains(term) | Role::name.contains(term)),
        );
        let query = query.filter(self.code.as_ref().map(|code| Role::code.eq(code.trim().to_uppercase())));

        let descending = self.direction() == Direction::Desc;
        match self.sort.unwrap_or(RoleSort::Id) {
            RoleSort::Id => {
                if descending {
                    query.order_by(Role::id.desc())
                } else {
                    query.order_by(Role::id.asc())
                }
            }
            RoleSort::Code => {
                if descending {
                    query.order_by(Role::code.desc()).order_by(Role::id.desc())
                } else {
                    query.order_by(Role::code.asc()).order_by(Role::id.asc())
                }
            }
            RoleSort::Name => {
                if descending {
                    query.order_by(Role::name.desc()).order_by(Role::id.desc())
                } else {
                    query.order_by(Role::name.asc()).order_by(Role::id.asc())
                }
            }
            RoleSort::CreatedAt => {
                if descending {
                    query.order_by(Role::created_at.desc()).order_by(Role::id.desc())
                } else {
                    query.order_by(Role::created_at.asc()).order_by(Role::id.asc())
                }
            }
        }
    }
}
