use super::{AuthResult, Identity};
use crate::application::user::dto::Registration;
use crate::domain::{
    errors::{Error, Result},
    user::{NewUser, Status},
};
use crate::interface::{
    jwt_manager::JwtManager,
    password_hasher::PasswordHasher,
    tx_manager::{ActiveTxManager, Transactions},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct AuthContext {
    pub tx: Transactions,
    pub jwt: Arc<Box<dyn JwtManager>>,
    pub passwords: Arc<Box<dyn PasswordHasher>>,
}

impl AuthContext {
    pub async fn prepare_registration(&self, input: Registration) -> Result<NewUser> {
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
    pub(super) async fn require_active(
        &self,
        tx: &dyn ActiveTxManager,
        user_id: Uuid,
    ) -> Result<()> {
        if tx.users().acquire(user_id).await?.status != Status::Active {
            return Err(Error::Forbidden);
        }
        Ok(())
    }
}
