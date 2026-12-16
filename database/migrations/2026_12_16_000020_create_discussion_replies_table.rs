use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("discussion_replies", |table| {
            table.id();
            table.foreign_id("discussion_id").constrained().cascade_on_delete();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.text("body");
            table.timestamps();
        })
        .await
}
