use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("commit_statuses", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("sha");
            table.string("context");
            table
                .enumeration("state", ["pending", "success", "failure", "error"])
                .default("pending");
            table.text("description").nullable();
            table.string("target_url").nullable();
            table
                .foreign_id("creator_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.unique(["repository_id", "sha", "context"]);
        })
        .await
}
