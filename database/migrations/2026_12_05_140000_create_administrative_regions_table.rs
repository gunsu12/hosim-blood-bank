use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("administrative_regions", |table| {
            table.string("code").length(10).primary();
            table.string("kemendagri_code").length(13).unique();
            table.string("parent_code").length(10).nullable();
            table.string("level").length(16);
            table.string("name").length(120);
            table.string("postal_code").length(5).nullable();
            table.timestamps();

            table.index(["level", "name"]);
            table.index(["parent_code", "name"]);
            table.index(["name"]);
        })
        .await
}
