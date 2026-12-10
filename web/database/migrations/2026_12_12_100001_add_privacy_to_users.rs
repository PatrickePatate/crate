use laravel::db::Transaction;

/// `visibility` remplace `public` : public (tout le monde), friends (comptes du serveur), private (moi seul).
/// Les détails d'un disque (notes perso, achat/état) ne sont plus partagés par défaut.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("visibility").length(10).default("friends");
            table.boolean("share_notes").default(false);
            table.boolean("share_purchase").default(false);
            table.boolean("share_listening").default(true);
        })
        .await?;

    tx.query("UPDATE users SET visibility = 'public' WHERE public = 1").statement().await?;

    tx.schema()
        .alter("users", |table| {
            table.drop_column("public");
        })
        .await
}
