use crate::domain::errors::Result;
use async_trait::async_trait;

#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: String) -> Result<String>;
    async fn verify(&self, password: String, hash: String) -> Result<()>;
}
