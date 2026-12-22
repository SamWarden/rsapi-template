use super::common::exists;
use crate::{
    domain::errors::Result, infra::db::TransactionalConnection, interface::repo::admin::AdminRepo,
};
use async_trait::async_trait;
use sea_orm::{ConnectionTrait, raw_sql};
use std::sync::Arc;
use uuid::Uuid;

pub struct Admins {
    pub db: Arc<TransactionalConnection>,
}

#[async_trait]
impl AdminRepo for Admins {
    async fn initialized_for_update(&self) -> Result<bool> {
        // There is no row to lock until the first administrator exists.
        self.db
            .execute_unprepared("LOCK TABLE admins IN SHARE ROW EXCLUSIVE MODE")
            .await?;
        exists(
            self.db.as_ref(),
            raw_sql!(Postgres, "SELECT 1 FROM admins LIMIT 1"),
        )
        .await
    }

    async fn add(&self, id: Uuid) -> Result<()> {
        self.db
            .execute_raw(raw_sql!(
                Postgres,
                "INSERT INTO admins (user_id) VALUES ({id})"
            ))
            .await?;
        Ok(())
    }
}
