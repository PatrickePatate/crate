use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("collections", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("kind").length(20).default("list");
            table.boolean("is_favorites").default(false);
            table.big_integer("position").default(0);
            table.timestamps();

            table.unique(["user_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("collection_vinyl", |table| {
            table.foreign_id("collection_id").constrained().cascade_on_delete();
            table.foreign_id("vinyl_id").constrained().cascade_on_delete();

            table.unique(["collection_id", "vinyl_id"]);
        })
        .await
}
