use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("suppliers", |table| {
            table.boolean("is_active").default(true);
            table.string("pks_number").length(100).nullable();

            table.index(["is_active"]);
        })
        .await
}
