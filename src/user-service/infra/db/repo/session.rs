use crate::{
    domain::{
        errors::{Error, Result},
        session::Session,
    },
    infra::db::TransactionalConnection,
    interface::repo::session::SessionRepo,
};
use async_trait::async_trait;
use sea_orm::{ConnectionTrait, raw_sql};
use std::sync::Arc;
use uuid::Uuid;

pub struct Sessions {
    pub db: Arc<TransactionalConnection>,
}

#[async_trait]
impl SessionRepo for Sessions {
    async fn create(&self, session: Session) -> Result<()> {
        self.db
            .execute_raw(raw_sql!(
                Postgres,
                "INSERT INTO sessions (id, user_id, refresh_hash, expires_at)
                 VALUES ({session.id}, {session.user_id}, {session.refresh_hash}, {session.expires_at})"
            ))
            .await?;
        Ok(())
    }

    async fn rotate(&self, session: Session, previous_hash: Vec<u8>) -> Result<()> {
        let update = self
            .db
            .execute_raw(raw_sql!(
                Postgres,
                "UPDATE sessions
                 SET refresh_hash = {session.refresh_hash}, expires_at = {session.expires_at}
                 WHERE id = {session.id} AND user_id = {session.user_id}
                   AND refresh_hash = {previous_hash} AND expires_at > now()"
            ))
            .await?;
        if update.rows_affected() != 1 {
            return Err(Error::Unauthorized);
        }
        Ok(())
    }

    async fn revoke(&self, id: Uuid, user_id: Uuid) -> Result<()> {
        self.db
            .execute_raw(raw_sql!(
                Postgres,
                "DELETE FROM sessions WHERE id = {id} AND user_id = {user_id}"
            ))
            .await?;
        Ok(())
    }

    async fn revoke_all(&self, user_id: Uuid) -> Result<()> {
        self.db
            .execute_raw(raw_sql!(
                Postgres,
                "DELETE FROM sessions WHERE user_id = {user_id}"
            ))
            .await?;
        Ok(())
    }
}
