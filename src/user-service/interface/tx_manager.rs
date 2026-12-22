use crate::domain::errors::Result;
use async_trait::async_trait;

#[async_trait]
pub trait TxManager: Send + Sync {
    async fn begin(&self) -> Result<()>;
    async fn commit(&self) -> Result<()>;
    async fn rollback(&self) -> Result<()>;
}
