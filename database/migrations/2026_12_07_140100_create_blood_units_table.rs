use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blood_units", |table| {
            table.uuid("id").primary();
            table.string("bag_number").length(64);
            table.string("division_code").length(8).default("00");
            table.string("tube_number").length(64).nullable();
            table.string("isbt_product_code").length(16).nullable();
            table
                .foreign_uuid("parent_unit_id")
                .nullable()
                .references("blood_units")
                .null_on_delete();
            table
                .foreign_uuid("supplier_uuid")
                .references("suppliers")
                .column("uuid")
                .restrict_on_delete();
            table
                .foreign_uuid("blood_receipt_id")
                .nullable()
                .references("blood_receipts")
                .null_on_delete();
            table
                .foreign_uuid("blood_component_id")
                .references("blood_components")
                .restrict_on_delete();
            table
                .foreign_uuid("storage_id")
                .nullable()
                .references("storages")
                .restrict_on_delete();
            table.string("shelf_position").length(50).nullable();
            table.string("abo_group").length(4);
            table.string("rhesus").length(12);
            table.integer("volume_ml");
            table.string("bag_type").length(24).default("double");
            table.string("anticoagulant").length(24).default("cpda1");
            table.text("special_attributes").nullable();
            table.timestamp("collected_at");
            table.timestamp("processed_at").nullable();
            table.timestamp("received_at");
            table.date("return_due_date").nullable();
            table.timestamp("expires_at");
            table.string("imltd_status").length(24).default("non_reactive");
            table.string("physical_check_status").length(24).default("pass");
            table.boolean("blood_group_confirmed").default(false);
            table.boolean("cold_chain_compromised").default(false);
            table.string("status").length(32).default("quarantined");
            table.text("status_reason").nullable();
            table.foreign_id("created_by").references("users").restrict_on_delete();
            table.foreign_id("updated_by").nullable().references("users").null_on_delete();
            table.timestamps();

            table.unique(["bag_number", "division_code"]);
            table.index(["status", "blood_component_id", "abo_group", "rhesus", "expires_at"]);
            table.index(["status", "return_due_date"]);
            table.index(["storage_id", "status"]);
            table.index(["blood_receipt_id"]);
            table.index(["supplier_uuid"]);
        })
        .await
}
