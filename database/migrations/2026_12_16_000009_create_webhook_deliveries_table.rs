use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("webhook_deliveries", |table| {
            table.id();
            table.foreign_id("webhook_id").constrained().cascade_on_delete();
            table.string("event");
            table.text("payload");
            table.integer("response_status").nullable();
            table.text("response_body").nullable();
            table.text("error").nullable();
            table.timestamp("delivered_at").nullable();
            table.timestamps();

            table.index(["webhook_id", "id"]);
        })
        .await
}
