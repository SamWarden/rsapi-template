use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE outbox (
                    id uuid PRIMARY KEY,
                    event_type text NOT NULL,
                    occurred_at timestamptz NOT NULL,
                    data jsonb NOT NULL,
                    attempts integer NOT NULL DEFAULT 0,
                    published_at timestamptz
                );
                CREATE INDEX outbox_pending ON outbox (attempts, occurred_at, id)
                    WHERE published_at IS NULL;
                CREATE INDEX outbox_published ON outbox (published_at)
                    WHERE published_at IS NOT NULL;",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE outbox")
            .await?;
        Ok(())
    }
}
