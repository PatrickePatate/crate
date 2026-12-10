use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wishes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("discogs_id");
            table.string("artist");
            table.string("title");
            table.big_integer("year").nullable();
            table.string("cover_url").nullable();
            table.timestamps();

            table.unique(["user_id", "discogs_id"]);
        })
        .await
}
