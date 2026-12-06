use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permissions", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("slug").unique();
            table.string("module");
            table.text("description").nullable();
            table.timestamps();

            table.index(["module", "name"]);
        })
        .await
}
