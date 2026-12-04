use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stations", |table| {
            table.id();
            table.string("name");
            table.string("ocpp_identity").unique();
            table.string("city");
            table.integer("power_kw");
            table.string("status").default("offline");
            table.timestamps();
        })
        .await
}
