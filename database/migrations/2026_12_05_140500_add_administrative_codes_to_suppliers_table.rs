use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("suppliers", |table| {
            table.string("province_code").length(2).nullable();
            table.string("city_code").length(4).nullable();
            table.string("district_code").length(6).nullable();
            table.string("village_code").length(10).nullable();
            table.string("postal_code").length(5).nullable();
            table.string("rt").length(3).nullable();
            table.string("rw").length(3).nullable();

            table.index(["province_code"]);
            table.index(["city_code"]);
            table.index(["district_code"]);
            table.index(["village_code"]);
        })
        .await
}
