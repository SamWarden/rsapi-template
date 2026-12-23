use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
            CREATE TABLE users (
                id uuid PRIMARY KEY,
                email text NOT NULL UNIQUE,
                password_hash text NOT NULL,
                username text NOT NULL UNIQUE CHECK (username ~ '^[A-Za-z0-9_]{5,}$'),
                first_name text NOT NULL CHECK (btrim(first_name) <> ''),
                last_name text,
                status text NOT NULL CHECK (status IN ('active', 'inactive')),
                created_at timestamptz NOT NULL,
                updated_at timestamptz NOT NULL
            );
            CREATE INDEX users_created_at_id ON users (created_at, id);
            CREATE TABLE admins (
                user_id uuid PRIMARY KEY REFERENCES users ON DELETE CASCADE
            );
            CREATE TABLE sessions (
                id uuid PRIMARY KEY,
                user_id uuid NOT NULL REFERENCES users ON DELETE CASCADE,
                refresh_hash bytea NOT NULL,
                expires_at timestamptz NOT NULL
            );
            CREATE INDEX sessions_user_id ON sessions (user_id);
        "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE sessions, admins, users")
            .await?;
        Ok(())
    }
}
