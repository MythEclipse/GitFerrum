use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pull_requests", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.big_integer("number");
            table.string("title");
            table.text("body").nullable();
            table.enumeration("state", ["open", "closed", "merged"]).default("open");
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.string("source_branch");
            table.string("target_branch");
            table.string("merge_commit").nullable();
            table.timestamp("merged_at").nullable();
            table
                .foreign_id("merged_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.unique(["repository_id", "number"]);
            table.index(["repository_id", "state"]);
        })
        .await
}
