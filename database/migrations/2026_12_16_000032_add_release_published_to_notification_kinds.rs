use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    match tx.driver() {
        Driver::Postgres => {
            tx.query("ALTER TABLE notifications DROP CONSTRAINT IF EXISTS notifications_kind_check")
                .statement()
                .await?;
            tx.query(
                "ALTER TABLE notifications ADD CONSTRAINT notifications_kind_check CHECK (kind IN \
                 ('issue_opened', 'issue_commented', 'issue_closed', 'pull_request_opened', \
                 'pull_request_commented', 'pull_request_reviewed', 'pull_request_merged', \
                 'pull_request_closed', 'mention', 'review_requested', 'release_published'))",
            )
            .statement()
            .await?;
        }
        Driver::MySql | Driver::MariaDb => {
            tx.query(
                "ALTER TABLE notifications MODIFY kind ENUM('issue_opened', 'issue_commented', \
                 'issue_closed', 'pull_request_opened', 'pull_request_commented', \
                 'pull_request_reviewed', 'pull_request_merged', 'pull_request_closed', \
                 'mention', 'review_requested', 'release_published') NOT NULL DEFAULT 'issue_opened'",
            )
            .statement()
            .await?;
        }
        // SQLite enforces enum() as a CHECK that can't be altered in place (Postgres deployment).
        Driver::Sqlite => {}
    }

    Ok(())
}
