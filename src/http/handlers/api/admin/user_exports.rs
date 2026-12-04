//! `GET /api/admin/users/export`, AromaCare's `baseExport`: the list's filters, no paging.

use laravel::http::Download;
use laravel::prelude::*;

use crate::http::api_base::Csv;
use crate::http::query_filter::UserFilter;
use crate::models::User;

pub async fn show(Query(filter): Query<UserFilter>) -> laravel::Result<Download> {
    let rows = filter.apply(User::query()).get().await?;

    let mut csv = Csv::new([
        "id",
        "name",
        "email",
        "isAdmin",
        "active",
        "roles",
        "createdAt",
        "updatedAt",
    ]);

    for user in rows {
        let roles = user.roles().get().await?;
        let codes: Vec<String> = roles.into_iter().map(|role| role.code).collect();

        csv.push([
            user.id.to_string(),
            user.name,
            user.email,
            user.is_admin.to_string(),
            user.active.to_string(),
            codes.join(";"),
            user.created_at.to_string(),
            user.updated_at.to_string(),
        ]);
    }

    Ok(csv.download("users"))
}
