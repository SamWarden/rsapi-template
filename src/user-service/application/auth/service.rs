use super::{AuthResult, Identity};
use crate::{
    domain::{
        errors::Result,
        user::{NewUser, PasswordService, UserService},
    },
    interface::{jwt_manager::JwtManager, reader::user::UserReader, repo::session::SessionRepo},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct AuthService {
    pub user_reader: Arc<dyn UserReader>,
    pub password_service: Arc<PasswordService>,
    pub user_service: Arc<UserService>,
    pub jwt: Arc<dyn JwtManager>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl AuthService {
    pub async fn login(&self, email: &str, password: String) -> Result<AuthResult> {
        let email = UserService::email(email)?;
        let (user_id, password_hash) = self.user_reader.credentials(&email).await?;
        self.password_service
            .verify(password, password_hash)
            .await?;
        self.user_service.require_active(user_id).await?;
        self.start_session(user_id).await
    }

    pub async fn signup(&self, input: NewUser) -> Result<AuthResult> {
        let user = self.user_service.create(input).await?;
        self.start_session(user.id).await
    }

    async fn start_session(&self, user_id: Uuid) -> Result<AuthResult> {
        let (tokens, session) = self.jwt.issue(Identity {
            user_id,
            session_id: Uuid::now_v7(),
        })?;
        self.session_repo.create(session).await?;
        Ok(tokens)
    }
}
