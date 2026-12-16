use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lfs_quotas", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.big_integer("quota_bytes");
            table.timestamps();

            table.unique(["repository_id"]);
        })
        .await
}
