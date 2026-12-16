use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("team_repositories", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.enumeration("role", ["read", "write", "admin"]).default("read");
            table.timestamps();

            table.unique(["team_id", "repository_id"]);
        })
        .await
}
