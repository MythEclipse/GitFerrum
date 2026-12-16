use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pull_request_inline_comments", |table| {
            table.id();
            table.foreign_id("pull_request_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("path");
            table.big_integer("line");
            table.text("body");
            table.timestamps();

            table.index(["pull_request_id", "path", "line"]);
        })
        .await
}
