use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("branch_protection_checks", |table| {
            table.id();
            table
                .foreign_id("branch_protection_id")
                .constrained()
                .cascade_on_delete();
            table.string("context");
            table.timestamps();

            table.unique(["branch_protection_id", "context"]);
        })
        .await
}
