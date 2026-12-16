use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("pull_request_inline_comments", |table| {
            table.timestamp("resolved_at").nullable();
            table
                .foreign_id("resolved_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
        })
        .await
}
