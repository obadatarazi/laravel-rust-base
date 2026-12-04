use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examples", |table| {
            table.id();
            table.string("title").unique();
            table.string("slug").index();
            table.text("description").nullable();
            table.boolean("publish").default(false);
            table.timestamps();
        })
        .await
}
