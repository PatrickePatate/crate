use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("api_token").length(64).nullable().unique();
        })
        .await?;

    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().cascade_on_delete();
            table.string("code").unique();
            table.timestamp("accepted_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("vinyls", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("discogs_id");
            table.string("artist");
            table.string("title");
            table.big_integer("year").nullable();
            table.string("label").nullable();
            table.json("genres").default("[]");
            table.boolean("has_cover").default(false);
            table.json("tracklist").default("[]");
            table.string("spotify_album_id").nullable();
            table.string("purchase_date").nullable();
            table.string("condition").nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.unique(["user_id", "discogs_id"]);
            table.index(["user_id", "artist"]);
        })
        .await
}
