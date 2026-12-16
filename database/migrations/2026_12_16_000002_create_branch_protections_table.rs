use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("branch_protections", |table| {
            table.id();
            table.foreign_id("repository_id").constrained().cascade_on_delete();
            table.string("pattern");
            table.integer("required_approvals").default(0);
            table.boolean("restrict_pushes").default(false);
            table.boolean("allow_deletions").default(false);
            table.timestamps();

            table.unique(["repository_id", "pattern"]);
        })
        .await
}
