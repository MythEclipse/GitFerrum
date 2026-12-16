use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("runners", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash");
            table.string("token_prefix");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("last_seen_at").nullable();
            table.timestamps();

            table.unique(["repository_id", "name"]);
            table.unique(["token_hash"]);
        })
        .await
}
