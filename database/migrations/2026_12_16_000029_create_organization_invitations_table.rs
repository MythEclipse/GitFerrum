use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organization_invitations", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("invited_by_id")
                .references("users")
                .cascade_on_delete();
            table.enumeration("role", ["owner", "member"]).default("member");
            table.timestamps();

            table.unique(["organization_id", "user_id"]);
        })
        .await
}
