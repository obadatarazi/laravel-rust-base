use laravel::db::AnyTransaction;

/// Refresh tokens, 2FA columns, recovery codes, login challenges, and a `protected` flag on
/// roles. Existing users and tokens are left in place.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.text("two_factor_secret").nullable();
            table.timestamp("two_factor_confirmed_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("roles", |table| {
            table.boolean("protected").default(false);
        })
        .await?;

    tx.schema()
        .create("refresh_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.string("family").length(64).index();
            table
                .foreign_id("access_token_id")
                .nullable()
                .references("personal_access_tokens")
                .null_on_delete();
            table.timestamp("expires_at").index();
            table.timestamp("replaced_at").nullable();
            table.foreign_id("replaced_by_id").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("two_factor_recovery_codes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("code_hash").length(64);
            table.timestamp("used_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("auth_challenges", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.string("purpose").length(32);
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await
}
