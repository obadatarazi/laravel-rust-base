use laravel::db::AnyTransaction;

/// Roles and their permissions, AromaCare's spatie/laravel-permission tables in a smaller form:
///
/// - `roles`: one row per role (`SUPER_ADMIN`, or roles you add), AromaCare's `roles.code`;
/// - `role_permissions`: the permission names a role grants (`PERMISSION_SHOW_EXAMPLE`, ...);
/// - `role_user`: which users have which roles.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("code").length(100).unique();
            table.string("name");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("role_permissions", |table| {
            table.id();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.string("permission").length(100);

            table.unique(["role_id", "permission"]);
        })
        .await?;

    tx.schema()
        .create("role_user", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();

            table.unique(["role_id", "user_id"]);
        })
        .await
}
