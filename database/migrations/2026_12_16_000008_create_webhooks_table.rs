use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhooks", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("url");
            table.string("secret").nullable();
            table.text("events");
            table.boolean("active").default(true);
            table.timestamps();

            table.index(["repository_id", "active"]);
        })
        .await
}
