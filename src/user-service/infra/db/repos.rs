use super::session::DbSession;
use super::users::{Entity, status};
use crate::{
    domain::{
        errors::{Error, Result},
        session::Session,
        user::User,
    },
    interface::repo::{admin::AdminRepo, session::SessionRepo, user::UserRepo},
};
use async_trait::async_trait;
use sea_orm::{ConnectionTrait, EntityTrait, QuerySelect, raw_sql};
use std::sync::Arc;
use uuid::Uuid;

pub struct Users {
    pub session: Arc<DbSession>,
}

pub struct Sessions {
    pub session: Arc<DbSession>,
}

pub struct Admins {
    pub session: Arc<DbSession>,
}

#[async_trait]
impl UserRepo for Users {
    async fn acquire(&self, id: Uuid) -> Result<User> {
        let tx = self.session.require_transaction().await?;
        Entity::find_by_id(id)
            .lock_exclusive()
            .one(&*tx)
            .await?
            .map(Into::into)
            .ok_or(Error::UserNotFound)
    }

    async fn username_exists(&self, username: &str) -> Result<bool> {
        let tx = self.session.require_transaction().await?;
        Ok(tx
            .query_one_raw(raw_sql!(
                Postgres,
                "SELECT 1 FROM users WHERE username = {username}"
            ))
            .await?
            .is_some())
    }

    async fn add(&self, user: &User, password_hash: &str) -> Result<()> {
        let tx = self.session.require_transaction().await?;
        let state = status(user.status);
        tx.execute_raw(raw_sql!(Postgres,
            "INSERT INTO users (id,email,password_hash,username,first_name,last_name,status,created_at,updated_at)
             VALUES ({user.id},{user.email},{password_hash},{user.username},{user.first_name},
                     {user.last_name},{state},{user.created_at},{user.updated_at})")).await?;
        Ok(())
    }

    async fn save(&self, user: &User) -> Result<()> {
        let tx = self.session.require_transaction().await?;
        let state = status(user.status);
        tx.execute_raw(raw_sql!(Postgres,
            "UPDATE users SET username={user.username}, first_name={user.first_name}, last_name={user.last_name},
             status={state}, updated_at={user.updated_at} WHERE id={user.id}")).await?;
        Ok(())
    }
}

#[async_trait]
impl AdminRepo for Admins {
    async fn initialized_for_update(&self) -> Result<bool> {
        let tx = self.session.require_transaction().await?;
        // There is no row to lock until the first administrator exists.
        tx.execute_unprepared("LOCK TABLE admins IN SHARE ROW EXCLUSIVE MODE")
            .await?;
        Ok(tx
            .query_one_raw(raw_sql!(Postgres, "SELECT 1 FROM admins LIMIT 1"))
            .await?
            .is_some())
    }

    async fn add(&self, id: Uuid) -> Result<()> {
        let tx = self.session.require_transaction().await?;
        tx.execute_raw(raw_sql!(
            Postgres,
            "INSERT INTO admins (user_id) VALUES ({id})"
        ))
        .await?;
        Ok(())
    }
}

#[async_trait]
impl SessionRepo for Sessions {
    async fn create(&self, s: Session) -> Result<()> {
        let tx = self.session.require_transaction().await?;
        tx.execute_raw(raw_sql!(
            Postgres,
            "INSERT INTO sessions (id,user_id,refresh_hash,expires_at)
             VALUES ({s.id},{s.user_id},{s.refresh_hash},{s.expires_at})"
        ))
        .await?;
        Ok(())
    }

    async fn rotate(&self, s: Session, previous_hash: Vec<u8>) -> Result<()> {
        let tx = self.session.require_transaction().await?;
        let update = tx.execute_raw(raw_sql!(Postgres,
            "UPDATE sessions SET refresh_hash={s.refresh_hash}, expires_at={s.expires_at}
             WHERE id={s.id} AND user_id={s.user_id} AND refresh_hash={previous_hash} AND expires_at > now()")).await?;
        if update.rows_affected() != 1 {
            return Err(Error::Unauthorized);
        }
        Ok(())
    }

    async fn revoke(&self, id: Uuid, user_id: Uuid) -> Result<()> {
        let tx = self.session.require_transaction().await?;
        tx.execute_raw(raw_sql!(
            Postgres,
            "DELETE FROM sessions WHERE id={id} AND user_id={user_id}"
        ))
        .await?;
        Ok(())
    }

    async fn revoke_all(&self, user_id: Uuid) -> Result<()> {
        let tx = self.session.require_transaction().await?;
        tx.execute_raw(raw_sql!(
            Postgres,
            "DELETE FROM sessions WHERE user_id={user_id}"
        ))
        .await?;
        Ok(())
    }
}
