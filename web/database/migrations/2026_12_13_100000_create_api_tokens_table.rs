use laravel::db::Transaction;

/// Un jeton par appareil : `users.api_token` (un seul) devient la table `api_tokens`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.string("name").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.query("INSERT INTO api_tokens (user_id, token, name, created_at, updated_at) SELECT id, api_token, 'Desktop', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM users WHERE api_token IS NOT NULL")
        .statement()
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.drop_column("api_token");
        })
        .await
}
