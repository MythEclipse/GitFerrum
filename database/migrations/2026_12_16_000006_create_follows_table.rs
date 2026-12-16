use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("follows", |table| {
            table.id();
            table.foreign_id("follower_id").references("users").cascade_on_delete();
            table.foreign_id("followed_id").references("users").cascade_on_delete();
            table.timestamps();

            table.unique(["follower_id", "followed_id"]);
        })
        .await
}
