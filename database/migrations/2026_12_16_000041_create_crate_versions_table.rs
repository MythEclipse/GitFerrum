use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("crate_versions", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("version");
            table.string("checksum");
            table.text("metadata");
            table.big_integer("size_bytes");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.unique(["repository_id", "name", "version"]);
        })
        .await
}
