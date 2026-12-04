use laravel::db::Builder;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use super::catalog::{self, FilterCatalog, FilterField, FilterLocation, FilterTarget, FilterType};
use super::{Direction, QueryFilter};
use crate::models::{Role, User};

#[laravel::query]
#[derive(Debug, Serialize)]
pub struct UserFilter {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub is_admin: Option<bool>,
    pub active: Option<bool>,
    #[validate(min_value(1))]
    pub role: Option<i64>,
    pub sort: Option<UserSort>,
    pub direction: Option<Direction>,
    #[validate(min_value(1))]
    pub limit: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserSort {
    Id,
    Name,
    Email,
    CreatedAt,
}

impl UserSort {
    pub const COLUMNS: &'static [&'static str] = &["id", "name", "email", "created_at"];
    pub const DEFAULT: &'static str = "id";
}

impl QueryFilter for UserFilter {
    fn requested_limit(&self) -> Option<u64> {
        self.limit
    }

    fn requested_direction(&self) -> Option<Direction> {
        self.direction
    }
}

impl UserFilter {
    pub const SEARCH_COLUMNS: &'static [&'static str] = &["name", "email"];

    pub const FIELDS: &'static [FilterField] = &[
        catalog::PAGE,
        catalog::LIMIT,
        catalog::sort(UserSort::COLUMNS, UserSort::DEFAULT),
        catalog::DIRECTION,
        catalog::search(Self::SEARCH_COLUMNS),
        FilterField {
            name: "is_admin",
            location: FilterLocation::Query,
            typ: FilterType::Boolean,
            description: "Filter: only admin users (`true`) or only non-admins (`false`).",
            example: "true",
            required: false,
            default: None,
            minimum: None,
            maximum: None,
            max_length: None,
            values: Some(&["true", "false"]),
            search_columns: None,
            used_on: &[FilterTarget::List, FilterTarget::Export],
            on_website: false,
            on_admin: true,
        },
        FilterField {
            name: "active",
            location: FilterLocation::Query,
            typ: FilterType::Boolean,
            description: "Filter: only active (`true`) or inactive (`false`) users.",
            example: "true",
            required: false,
            default: None,
            minimum: None,
            maximum: None,
            max_length: None,
            values: Some(&["true", "false"]),
            search_columns: None,
            used_on: &[FilterTarget::List, FilterTarget::Export],
            on_website: false,
            on_admin: true,
        },
        FilterField {
            name: "role",
            location: FilterLocation::Query,
            typ: FilterType::Integer,
            description: "Filter: only users who hold this role id. AromaCare's `role` filter.",
            example: "1",
            required: false,
            default: None,
            minimum: Some(1),
            maximum: None,
            max_length: None,
            values: None,
            search_columns: None,
            used_on: &[FilterTarget::List, FilterTarget::Export],
            on_website: false,
            on_admin: true,
        },
    ];

    pub const CATALOG: FilterCatalog = FilterCatalog {
        resource: "users",
        website_list: "",
        admin_list: "/api/admin/users",
        export: Some("/api/admin/users/export"),
        fields: Self::FIELDS,
    };

    pub fn apply(&self, query: Builder<User>) -> Builder<User> {
        let query = query.filter(
            self.search
                .as_ref()
                .map(|term| User::name.contains(term) | User::email.contains(term)),
        );
        let query = query.filter(self.is_admin.map(|value| User::is_admin.eq(value)));
        let query = query.filter(self.active.map(|value| User::active.eq(value)));
        let query = query.filter(self.role.map(|role_id| User::roles.exists_where(Role::id.eq(role_id))));

        let descending = self.direction() == Direction::Desc;
        match self.sort.unwrap_or(UserSort::Id) {
            UserSort::Id => {
                if descending {
                    query.order_by(User::id.desc())
                } else {
                    query.order_by(User::id.asc())
                }
            }
            UserSort::Name => {
                if descending {
                    query.order_by(User::name.desc()).order_by(User::id.desc())
                } else {
                    query.order_by(User::name.asc()).order_by(User::id.asc())
                }
            }
            UserSort::Email => {
                if descending {
                    query.order_by(User::email.desc()).order_by(User::id.desc())
                } else {
                    query.order_by(User::email.asc()).order_by(User::id.asc())
                }
            }
            UserSort::CreatedAt => {
                if descending {
                    query.order_by(User::created_at.desc()).order_by(User::id.desc())
                } else {
                    query.order_by(User::created_at.asc()).order_by(User::id.asc())
                }
            }
        }
    }
}
