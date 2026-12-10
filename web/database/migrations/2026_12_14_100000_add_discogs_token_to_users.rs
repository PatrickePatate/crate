use laravel::db::Transaction;

/// Discogs n'accorde qu'un token personnel par compte : il est partagé par tous les clients desktop.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.text("discogs_token").nullable(); // chiffré avec APP_KEY
        })
        .await
}
