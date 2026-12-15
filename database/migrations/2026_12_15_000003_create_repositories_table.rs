use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("repositories", |table| {
            table.id();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.enumeration("visibility", ["public", "private"]).default("public");
            table.string("default_branch").default("main");
            table.timestamp("archived_at").nullable();
            table.timestamp("pushed_at").nullable();
            table.timestamps();

            table.unique(["owner_id", "name"]);
        })
        .await
}
