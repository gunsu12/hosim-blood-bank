use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("storages", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.foreign_uuid("location_id").constrained().restrict_on_delete();
            table.text("description").nullable();
            table.string("type");
            table.timestamps();

            table.index(["name"]);
            table.index(["location_id"]);
            table.index(["type"]);
        })
        .await
}
