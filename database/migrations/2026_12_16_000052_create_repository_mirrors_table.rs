use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("repository_mirrors", |table| {
            table.id();
            table
                .foreign_id("repository_id")
                .unique()
                .constrained()
                .cascade_on_delete();
            table.text("source_path");
            table.timestamp("last_synced_at").nullable();
            table.text("last_error").nullable();
            table.timestamps();
        })
        .await
}
