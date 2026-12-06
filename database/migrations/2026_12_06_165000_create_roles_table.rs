use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("slug").unique();
            table.text("description").nullable();
            table.boolean("is_system").default(false);
            table.timestamps();

            table.index(["name"]);
        })
        .await
}
