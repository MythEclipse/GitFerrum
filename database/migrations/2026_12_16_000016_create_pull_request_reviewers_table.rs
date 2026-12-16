use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pull_request_reviewers", |table| {
            table.id();
            table.foreign_id("pull_request_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("requested_by_id")
                .references("users")
                .cascade_on_delete();
            table.timestamps();

            table.unique(["pull_request_id", "user_id"]);
        })
        .await
}
