//! `GET /api/admin/roles/export`, AromaCare's `baseExport`: the list's filters, no paging.

use laravel::http::Download;
use laravel::prelude::*;

use crate::http::api_base::Csv;
use crate::http::query_filter::RoleFilter;
use crate::models::{Role, RolePermission};

pub async fn show(Query(filter): Query<RoleFilter>) -> laravel::Result<Download> {
    let rows = filter.apply(Role::query()).get().await?;

    let mut csv = Csv::new([
        "id",
        "code",
        "name",
        "protected",
        "permissions",
        "createdAt",
        "updatedAt",
    ]);

    for role in rows {
        let mut permissions: Vec<String> = RolePermission::query()
            .filter(RolePermission::role_id.eq(role.id))
            .get()
            .await?
            .into_iter()
            .map(|row| row.permission)
            .collect();
        permissions.sort();
        permissions.dedup();

        let protected = role.is_protected();
        csv.push([
            role.id.to_string(),
            role.code,
            role.name,
            protected.to_string(),
            permissions.join(";"),
            role.created_at.to_string(),
            role.updated_at.to_string(),
        ]);
    }

    Ok(csv.download("roles"))
}
