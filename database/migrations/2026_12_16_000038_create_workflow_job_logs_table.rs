use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_job_logs", |table| {
            table.id();
            table.foreign_id("workflow_job_id").constrained().cascade_on_delete();
            table.text("content");
            table.timestamps();
        })
        .await
}
