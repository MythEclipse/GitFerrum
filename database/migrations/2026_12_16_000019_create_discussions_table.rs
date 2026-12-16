use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("discussions", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.big_integer("number");
            table.string("title");
            table.text("body").nullable();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.timestamps();

            table.unique(["repository_id", "number"]);
        })
        .await
}
