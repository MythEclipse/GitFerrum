use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("repositories", |table| {
            table
                .foreign_id("organization_id")
                .nullable()
                .references("organizations")
                .restrict_on_delete();
            // Organization repositories add a second owner kind, so the original
            // (owner_id, name) uniqueness is replaced by an owner lookup index plus a unique
            // (organization_id, name): personal repository names stay unique through the
            // application checks, organization repositories are unique per organization.
            table.drop_unique(["owner_id", "name"]);
            table.index(["owner_id", "name"]);
            table.unique(["organization_id", "name"]);
        })
        .await
}
