use crate::domain::{errors::Result, session::Session};
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait SessionRepo: Send + Sync {
    async fn create(&self, session: Session) -> Result<()>;
    async fn rotate(&self, session: Session, previous_hash: Vec<u8>) -> Result<()>;
    async fn revoke(&self, id: Uuid, user_id: Uuid) -> Result<()>;
    async fn revoke_all(&self, user_id: Uuid) -> Result<()>;
}
