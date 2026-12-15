use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issue_label", |table| {
            table.foreign_id("issue_id").constrained().cascade_on_delete();
            table.foreign_id("label_id").constrained().cascade_on_delete();

            table.unique(["issue_id", "label_id"]);
        })
        .await
}
