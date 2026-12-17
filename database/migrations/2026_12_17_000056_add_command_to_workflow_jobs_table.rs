use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("workflow_jobs", |table| {
            table.string("command").default("");
        })
        .await
}
