use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("suppliers", |table| {
            table.string("facility_code").length(32).nullable().unique();
            table.string("supplier_type").length(32).default("utd_pmi");
            table.date("pks_valid_until").nullable();
            table.integer("default_retention_days").nullable();
            table.integer("default_return_before_expiry_days").nullable();
            table.text("return_policy_notes").nullable();

            table.index(["supplier_type"]);
            table.index(["pks_valid_until"]);
        })
        .await
}
