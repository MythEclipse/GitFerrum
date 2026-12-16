use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_artifacts", |table| {
            table.id();
            table.foreign_id("workflow_run_id").constrained().cascade_on_delete();
            table
                .foreign_id("workflow_job_id")
                .nullable()
                .references("workflow_jobs")
                .null_on_delete();
            table.string("name");
            table.string("filename");
            table.big_integer("size_bytes");
            table.string("sha256");
            table
                .foreign_id("uploaded_by_runner_id")
                .nullable()
                .references("runners")
                .null_on_delete();
            table.timestamps();

            table.unique(["workflow_run_id", "name"]);
        })
        .await
}
