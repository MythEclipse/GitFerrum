use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // Users created through an OAuth provider have no password, so the column becomes nullable.
    tx.query("ALTER TABLE users ALTER COLUMN password DROP NOT NULL")
        .statement()
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.unique(["provider", "provider_id"]);
        })
        .await
}
