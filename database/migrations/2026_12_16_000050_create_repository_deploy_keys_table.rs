use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("repository_deploy_keys", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("fingerprint").unique();
            table.text("public_key");
            table.boolean("can_write").default(false);
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
