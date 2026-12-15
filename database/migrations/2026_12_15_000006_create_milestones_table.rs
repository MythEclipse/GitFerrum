use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("milestones", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("description").nullable();
            table.date("due_on").nullable();
            table.timestamp("closed_at").nullable();
            table.timestamps();

            table.index(["repository_id"]);
        })
        .await
}
