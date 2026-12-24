use crate::{
    domain::{errors::Result, event::Event},
    infra::db::{
        TransactionalConnection,
        schema::outbox::{ActiveModel, Entity},
    },
    interface::repo::event::EventRepo,
};
use async_trait::async_trait;
use sea_orm::{EntityTrait, Set};
use std::sync::Arc;

pub struct Events {
    pub db: Arc<TransactionalConnection>,
}

#[async_trait]
impl EventRepo for Events {
    async fn add(&self, event: Event) -> Result<()> {
        Entity::insert(ActiveModel {
            id: Set(event.id),
            event_type: Set(event.event_type.to_string()),
            occurred_at: Set(event.occurred_at),
            data: Set(serde_json::to_value(event.data).map_err(anyhow::Error::from)?),
            ..Default::default()
        })
        .exec_without_returning(self.db.as_ref())
        .await?;
        Ok(())
    }
}
