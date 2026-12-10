use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("vinyls", |table| {
            table.big_integer("master_id").nullable();
            table.string("country").nullable();
            table.json("tags").default("[]");
            table.double("price_low").nullable();
            table.double("price_median").nullable();
            table.string("price_currency").length(8).nullable();
            table.timestamp("priced_at").nullable();
        })
        .await
}
