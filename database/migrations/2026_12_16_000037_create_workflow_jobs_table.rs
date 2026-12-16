use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_jobs", |table| {
            table.id();
            table.foreign_id("workflow_run_id").constrained().cascade_on_delete();
            table.string("name");
            table
                .enumeration("status", ["queued", "in_progress", "success", "failure", "cancelled"])
                .default("queued");
            table
                .foreign_id("runner_id")
                .nullable()
                .references("runners")
                .null_on_delete();
            table.timestamp("started_at").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.unique(["workflow_run_id", "name"]);
        })
        .await
}
