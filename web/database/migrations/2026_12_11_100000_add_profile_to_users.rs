use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("handle").length(40).nullable().unique();
            table.boolean("public").default(false);
        })
        .await
}
