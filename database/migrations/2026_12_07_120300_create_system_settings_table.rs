use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("system_settings", |table| {
            table.uuid("id").primary();
            table.string("key").length(50).unique().default("default");
            table
                .string("receipt_verification_mode")
                .length(40)
                .default("two_step_verification");
            table.integer("return_due_warning_days").default(2);
            table.integer("expiry_warning_days").default(5);
            table.integer("default_min_stock_threshold").default(5);
            table.boolean("enforce_storage_component_match").default(true);
            table.boolean("enforce_storage_capacity").default(true);
            table.integer("max_room_temp_return_minutes").default(30);
            table.foreign_id("updated_by").nullable().references("users").null_on_delete();
            table.timestamps();
        })
        .await
}
