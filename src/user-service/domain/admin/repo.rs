use crate::domain::errors::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait AdminRepo: Send + Sync {
    async fn initialized_for_update(&self) -> Result<bool>;
    async fn add(&self, id: Uuid) -> Result<()>;
}
