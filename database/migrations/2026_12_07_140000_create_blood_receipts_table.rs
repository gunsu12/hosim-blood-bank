use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blood_receipts", |table| {
            table.uuid("id").primary();
            table.string("receipt_number").length(50).unique();
            table.string("delivery_note_number").length(100).nullable();
            table
                .foreign_uuid("supplier_uuid")
                .references("suppliers")
                .column("uuid")
                .restrict_on_delete();
            table.string("supply_scheme").length(32).default("dropping");
            table.integer("retention_days").nullable();
            table.date("return_due_date").nullable();
            table.timestamp("received_at");
            table.decimal("arrival_temp_c", 5, 2).nullable();
            table.string("transport_condition").length(32).default("good");
            table.string("delivered_by").length(150).nullable();
            table.foreign_id("received_by").references("users").restrict_on_delete();
            table
                .foreign_id("verified_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("verified_at").nullable();
            table.string("status").length(32).default("draft");
            table.text("notes").nullable();
            table.timestamps();

            table.index(["supplier_uuid"]);
            table.index(["delivery_note_number"]);
            table.index(["status"]);
            table.index(["received_at"]);
            table.index(["return_due_date"]);
        })
        .await
}
