use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("labels", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("color").length(6);
            table.text("description").nullable();
            table.timestamps();

            table.unique(["repository_id", "name"]);
        })
        .await
}
