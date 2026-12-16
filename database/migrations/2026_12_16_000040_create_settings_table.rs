use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("key");
            table.text("value");
            table.timestamps();

            table.unique(["key"]);
        })
        .await
}
