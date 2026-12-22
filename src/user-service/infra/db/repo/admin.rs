use super::common::lock_transaction;
use crate::{
    domain::errors::Result,
    infra::db::{
        TransactionalConnection,
        schema::admin::{ActiveModel, Entity},
    },
    interface::repo::admin::AdminRepo,
};
use async_trait::async_trait;
use sea_orm::{EntityTrait, SelectExt, Set};
use std::sync::Arc;
use uuid::Uuid;

const ADMIN_INIT_LOCK: i64 = i64::from_be_bytes(*b"adm-init");

pub struct Admins {
    pub db: Arc<TransactionalConnection>,
}

#[async_trait]
impl AdminRepo for Admins {
    async fn initialized_for_update(&self) -> Result<bool> {
        // Serialize initializers even when there is no administrator row to lock.
        lock_transaction(self.db.as_ref(), ADMIN_INIT_LOCK).await?;
        Ok(Entity::find().exists(self.db.as_ref()).await?)
    }

    async fn add(&self, id: Uuid) -> Result<()> {
        Entity::insert(ActiveModel { user_id: Set(id) })
            .exec_without_returning(self.db.as_ref())
            .await?;
        Ok(())
    }
}
