use laravel::db::Transaction;

/// Demande (accepted_at nul) puis amitié ; une seule ligne par paire, dans un sens ou l'autre. Démarre vide.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("friendships", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.foreign_id("friend_id").references("users").cascade_on_delete();
            table.timestamp("accepted_at").nullable();
            table.timestamps();

            table.unique(["user_id", "friend_id"]);
        })
        .await
}
