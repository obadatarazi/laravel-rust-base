use laravel::db::AnyTransaction;

/// One row per example and extra language, AromaCare's `<model>_translations` tables.
/// The default language (English) stays in `examples.title` / `examples.description`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("example_translations", |table| {
            table.id();
            table.foreign_id("example_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.text("description").nullable();
            table.timestamps();

            table.unique(["example_id", "locale"]);
        })
        .await
}
