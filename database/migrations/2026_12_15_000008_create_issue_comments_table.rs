use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issue_comments", |table| {
            table.id();
            table.foreign_id("issue_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("body");
            table.timestamps();

            table.index(["issue_id"]);
        })
        .await
}
