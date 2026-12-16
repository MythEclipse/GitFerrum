use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("actor_id").references("users").cascade_on_delete();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table
                .enumeration(
                    "kind",
                    [
                        "issue_opened",
                        "issue_commented",
                        "issue_closed",
                        "pull_request_opened",
                        "pull_request_commented",
                        "pull_request_reviewed",
                        "pull_request_merged",
                        "pull_request_closed",
                    ],
                )
                .default("issue_opened");
            table.string("subject");
            table.string("url");
            table.timestamp("read_at").nullable();
            table.timestamps();

            table.index(["user_id", "read_at"]);
        })
        .await
}
