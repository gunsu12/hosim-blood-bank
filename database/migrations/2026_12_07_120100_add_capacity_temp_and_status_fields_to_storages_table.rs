use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("storages", |table| {
            table.string("code").length(50).nullable().unique();
            table.integer("capacity").nullable();
            table.decimal("min_temp_c", 5, 2).nullable();
            table.decimal("max_temp_c", 5, 2).nullable();
            table.string("status").length(32).default("active");
            table.date("last_calibrated_at").nullable();
            table.date("next_calibration_at").nullable();

            table.index(["status"]);
            table.index(["next_calibration_at"]);
        })
        .await
}
