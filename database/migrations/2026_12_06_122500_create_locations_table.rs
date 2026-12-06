use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("locations", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.text("description").nullable();
            table.timestamps();

            table.index(["name"]);
        })
        .await
}
