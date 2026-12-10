use laravel::db::Transaction;

/// Modes (incognito, ne pas déranger), écoute en direct et messages entre potes.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("incognito").default(false);
            table.boolean("dnd").default(false);
            table.json("listening").nullable();
            table.timestamp("listening_at").nullable();
        })
        .await?;

    tx.schema()
        .create("messages", |table| {
            table.id();
            table.foreign_id("from_user_id").references("users").cascade_on_delete();
            table.foreign_id("to_user_id").references("users").cascade_on_delete();
            table.text("body").nullable();
            table.json("recommendation").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();

            table.index(["to_user_id", "from_user_id"]);
        })
        .await
}
