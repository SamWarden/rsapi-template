use async_trait::async_trait;
use time::OffsetDateTime;
use uuid::Uuid;

use super::errors::Result;

pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub refresh_hash: Vec<u8>,
    pub expires_at: OffsetDateTime,
}

#[async_trait]
pub trait SessionRepo: Send + Sync {
    async fn create(&self, session: Session) -> Result<()>;
    async fn rotate(&self, session: Session, previous_hash: Vec<u8>) -> Result<()>;
    async fn revoke(&self, id: Uuid, user_id: Uuid) -> Result<()>;
    async fn revoke_all(&self, user_id: Uuid) -> Result<()>;
}
