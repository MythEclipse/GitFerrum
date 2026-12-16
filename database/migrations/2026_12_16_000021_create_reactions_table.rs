use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reactions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("target_type");
            table.big_integer("target_id");
            table.string("reaction");
            table.timestamps();

            table.unique(["user_id", "target_type", "target_id", "reaction"]);
            table.index(["target_type", "target_id"]);
        })
        .await
}
