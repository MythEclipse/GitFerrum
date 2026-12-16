use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("releases", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("tag_name");
            table.string("name");
            table.text("body").nullable();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.boolean("prerelease").default(false);
            table.boolean("draft").default(false);
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.unique(["repository_id", "tag_name"]);
            table.index(["repository_id", "draft"]);
        })
        .await
}
