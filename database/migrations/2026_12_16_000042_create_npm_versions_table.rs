use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("npm_versions", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("version");
            table.string("filename");
            table.big_integer("size_bytes");
            table.string("sha256");
            table.string("shasum");
            table.string("integrity");
            table.text("metadata");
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
