pub mod command;

use super::db::{ActiveTxManager, Transactions};
use crate::domain::{
    errors::{Error, Result},
    session::Session,
    user::{NewUser, Status},
};
use async_trait::async_trait;
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema, Copy, Clone)]
pub struct Identity {
    pub user_id: Uuid,
    pub session_id: Uuid,
}

pub struct AuthResult {
    pub identity: Identity,
    pub access_token: String,
    pub refresh_token: String,
    pub access_ttl: time::Duration,
    pub refresh_ttl: time::Duration,
}

pub trait JwtManager: Send + Sync {
    fn issue(&self, identity: Identity) -> Result<(AuthResult, Session)>;
    fn access(&self, token: &str) -> Result<Identity>;
    fn refresh(&self, token: &str) -> Result<Identity>;
    fn fingerprint(&self, token: &str) -> Vec<u8>;
}

#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: String) -> Result<String>;
    async fn verify(&self, password: String, hash: String) -> Result<()>;
}

pub struct AuthContext {
    pub tx: Transactions,
    pub jwt: Arc<Box<dyn JwtManager>>,
    pub passwords: Arc<Box<dyn PasswordHasher>>,
}

impl AuthContext {
    pub async fn prepare_registration(
        &self,
        input: super::user::dto::Registration,
    ) -> Result<NewUser> {
        if input.password.chars().count() < 10 {
            return Err(Error::WeakPassword);
        }
        let password_hash = self.passwords.hash(input.password).await?;
        Ok(NewUser {
            email: input.email,
            username: input.username,
            first_name: input.first_name,
            last_name: input.last_name,
            password_hash,
        })
    }

    pub async fn start_session(
        &self,
        tx: &dyn ActiveTxManager,
        user_id: Uuid,
    ) -> Result<AuthResult> {
        let (tokens, session) = self.jwt.issue(Identity {
            user_id,
            session_id: Uuid::now_v7(),
        })?;
        tx.sessions().create(session).await?;
        Ok(tokens)
    }

    // Serialize session creation and rotation with deactivation.
    async fn require_active(&self, tx: &dyn ActiveTxManager, user_id: Uuid) -> Result<()> {
        if tx.users().acquire(user_id).await?.status != Status::Active {
            return Err(Error::Forbidden);
        }
        Ok(())
    }
}
