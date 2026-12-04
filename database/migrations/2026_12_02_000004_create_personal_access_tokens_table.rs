use laravel::db::AnyTransaction;

/// Admin API bearer tokens. Only the SHA-256 of a token is stored, so a database leak does not
/// expose live tokens (Laravel for Rust docs, authentication.md, "Stateless authentication").
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token").length(64).unique();
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await
}
