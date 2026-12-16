use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issues", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.big_integer("number");
            table.string("title");
            table.text("body").nullable();
            table.enumeration("state", ["open", "closed"]).default("open");
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table
                .foreign_id("milestone_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.timestamp("closed_at").nullable();
            table.timestamps();

            table.unique(["repository_id", "number"]);
            table.index(["repository_id", "state"]);
        })
        .await
}
