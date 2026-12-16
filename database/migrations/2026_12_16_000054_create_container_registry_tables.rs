use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("container_blobs", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("digest");
            table.big_integer("size_bytes");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
            table.unique(["repository_id", "digest"]);
        })
        .await?;
    tx.schema()
        .create("container_manifests", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("digest");
            table.string("media_type");
            table.big_integer("size_bytes");
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
            table.unique(["repository_id", "digest"]);
        })
        .await?;
    tx.schema()
        .create("container_tags", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("digest");
            table.timestamps();
            table.unique(["repository_id", "name"]);
        })
        .await?;
    tx.schema()
        .create("container_uploads", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("token").unique();
            table
                .foreign_id("created_by_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
        })
        .await
}
