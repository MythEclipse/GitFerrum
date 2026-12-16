use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("slug").unique();
            table.string("name");
            table.text("description").nullable();
            table.string("avatar_url").nullable();
            table.timestamps();
        })
        .await
}
