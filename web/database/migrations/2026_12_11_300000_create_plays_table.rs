use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("plays", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("vinyl_id").constrained().cascade_on_delete();
            table.timestamp("played_at");
            table.string("source").length(20).default("spotify");

            table.index(["user_id", "played_at"]);
            table.index(["vinyl_id", "played_at"]);
        })
        .await
}
