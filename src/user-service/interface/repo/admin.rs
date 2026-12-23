use crate::domain::{admin::Admin, errors::Result};
use async_trait::async_trait;

#[async_trait]
pub trait AdminRepo: Send + Sync {
    /// Hold the initialization lock until the transaction ends, even when no admin exists.
    async fn any_exists_for_update(&self) -> Result<bool>;
    async fn add(&self, admin: &Admin) -> Result<()>;
}
