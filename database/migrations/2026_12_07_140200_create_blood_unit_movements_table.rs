use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blood_unit_movements", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("blood_unit_id")
                .references("blood_units")
                .cascade_on_delete();
            table.string("action_type").length(32);
            table
                .foreign_uuid("from_storage_id")
                .nullable()
                .references("storages")
                .null_on_delete();
            table
                .foreign_uuid("to_storage_id")
                .nullable()
                .references("storages")
                .null_on_delete();
            table.string("from_status").length(32).nullable();
            table.string("to_status").length(32);
            table.foreign_id("actor_id").references("users").restrict_on_delete();
            table.text("reason").nullable();
            table.timestamp("occurred_at");
            table.timestamps();

            table.index(["blood_unit_id", "occurred_at"]);
            table.index(["action_type"]);
            table.index(["occurred_at"]);
        })
        .await
}
