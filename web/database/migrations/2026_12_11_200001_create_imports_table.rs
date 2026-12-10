use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imports", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind").length(20);
            table.string("source").nullable();
            table.string("status").length(20).default("running");
            table.big_integer("total").default(0);
            table.big_integer("done").default(0);
            table.big_integer("failed").default(0);
            table.text("error").nullable();
            table.timestamps();

            table.index(["user_id", "kind"]);
        })
        .await
}
