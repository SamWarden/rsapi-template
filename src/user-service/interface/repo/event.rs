use crate::domain::{errors::Result, event::Event};
use async_trait::async_trait;

#[async_trait]
pub trait EventRepo: Send + Sync {
    async fn add(&self, event: Event) -> Result<()>;
}
