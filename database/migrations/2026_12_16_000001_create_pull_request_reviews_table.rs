use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pull_request_reviews", |table| {
            table.id();
            table.foreign_id("pull_request_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.enumeration("state", ["approved", "changes_requested"]);
            table.text("body").nullable();
            table.timestamp("dismissed_at").nullable();
            table
                .foreign_id("dismissed_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.unique(["pull_request_id", "user_id"]);
        })
        .await
}
