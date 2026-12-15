use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash").unique();
            table.string("token_prefix").length(16);
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();

            table.index(["user_id"]);
        })
        .await
}
