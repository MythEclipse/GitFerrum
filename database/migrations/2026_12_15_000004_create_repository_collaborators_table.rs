use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("repository_collaborators", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.enumeration("role", ["read", "write", "admin"]).default("read");
            table.timestamps();

            table.unique(["repository_id", "user_id"]);
        })
        .await
}
