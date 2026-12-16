use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("repository_watches", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["user_id", "repository_id"]);
        })
        .await
}
