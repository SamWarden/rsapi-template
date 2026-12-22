use crate::domain::errors::Result;
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait AdminRepo: Send + Sync {
    /// Hold the initialization lock until the transaction ends, even when no admin exists.
    async fn any_exists_for_update(&self) -> Result<bool>;
    async fn add(&self, id: Uuid) -> Result<()>;
}
