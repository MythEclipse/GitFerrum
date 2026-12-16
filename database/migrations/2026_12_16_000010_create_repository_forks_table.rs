use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("repository_forks", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table
                .foreign_id("source_repository_id")
                .nullable()
                .references("repositories")
                .null_on_delete();
            table.timestamps();

            table.unique(["repository_id"]);
        })
        .await
}
