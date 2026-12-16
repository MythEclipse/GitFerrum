use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lfs_objects", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("oid");
            table.big_integer("size");
            table.timestamps();

            table.unique(["repository_id", "oid"]);
        })
        .await
}
