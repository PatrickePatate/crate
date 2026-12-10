use laravel::db::Transaction;

/// Profil : bio et photo ; shelves = collections rendues publiques, avec un mot par disque.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("bio").length(300).nullable();
            table.string("avatar").length(80).nullable();
        })
        .await?;

    tx.schema()
        .alter("collections", |table| {
            table.boolean("public").default(false);
        })
        .await?;

    tx.schema()
        .alter("collection_vinyl", |table| {
            table.string("note").length(300).nullable();
        })
        .await
}
