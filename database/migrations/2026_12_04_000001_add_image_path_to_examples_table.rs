use laravel::db::AnyTransaction;

/// Optional cover image for examples (`actions::uploads` on the `public` disk).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("examples", |table| {
            table.string("image_path").nullable();
        })
        .await
}
