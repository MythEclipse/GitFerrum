use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("two_factor_recovery_codes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("code_hash");
            table.timestamp("used_at").nullable();
            table.timestamps();

            table.unique(["code_hash"]);
        })
        .await
}
