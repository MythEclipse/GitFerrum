use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workflow_runs", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("workflow_name");
            table.string("workflow_path");
            table.string("event");
            table.string("reference");
            table.string("sha");
            table
                .enumeration("status", ["queued", "in_progress", "success", "failure", "cancelled"])
                .default("queued");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
        })
        .await
}
