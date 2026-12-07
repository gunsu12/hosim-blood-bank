use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blood_components", |table| {
            table.uuid("id").primary();
            table.string("code").length(20).unique();
            table.string("name").length(120);
            table.string("isbt_code").length(16).nullable();
            table.string("required_storage_type").length(32);
            table.decimal("min_temp_c", 5, 2);
            table.decimal("max_temp_c", 5, 2);
            table.integer("default_shelf_life_days");
            table.integer("default_volume_ml").nullable();
            table.integer("min_stock_threshold").default(5);
            table.boolean("is_returnable").default(true);
            table.boolean("is_active").default(true);
            table.text("description").nullable();
            table.timestamps();

            table.index(["required_storage_type"]);
            table.index(["is_active"]);
            table.index(["isbt_code"]);
        })
        .await
}
