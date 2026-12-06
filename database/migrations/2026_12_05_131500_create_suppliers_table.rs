use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.uuid("uuid").primary();
            table.string("name");
            table.string("location");
            table.string("call_center").nullable();
            table.string("whatsapp").nullable();
            table.string("email").nullable();
            table.string("website").nullable();
            table.string("latitude").nullable();
            table.string("longitude").nullable();
            table.text("addresses");
            table.string("contact_person").nullable();
            table.timestamps();

            table.index(["name"]);
            table.index(["location"]);
        })
        .await
}
