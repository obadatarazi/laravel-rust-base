use laravel::db::AnyTransaction;

/// AromaCare's `users.type` (ADMIN / CUSTOMER) and `users.active`. Only an active admin may use
/// `/api/admin` (see `src/policies/admin.rs`).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_admin").default(false);
            table.boolean("active").default(true);
        })
        .await
}
