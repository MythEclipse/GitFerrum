use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ssh_keys", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("fingerprint").unique();
            table.text("public_key");
            table.timestamp("last_used_at").nullable();
            table.timestamps();

            table.index(["user_id"]);
        })
        .await
}
