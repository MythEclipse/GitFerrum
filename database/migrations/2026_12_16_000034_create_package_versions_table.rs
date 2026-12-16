use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("package_versions", |table| {
            table.id();
            table.foreign_id("package_id").constrained().cascade_on_delete();
            table.string("version");
            table.string("filename");
            table.big_integer("size_bytes");
            table.string("sha256");
            table
                .foreign_id("uploaded_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();

            table.unique(["package_id", "version"]);
        })
        .await
}
