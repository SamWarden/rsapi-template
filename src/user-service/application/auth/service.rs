use super::{AuthResult, Identity};
use crate::{
    domain::{
        errors::Result,
        id::IdGenerator,
        user::{NewUser, UserService},
    },
    interface::{
        clock::Clock, jwt_manager::JwtManager, reader::user::UserReader, repo::session::SessionRepo,
    },
};
use std::sync::Arc;
use uuid::Uuid;

pub struct AuthService {
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<IdGenerator>,
    pub user_reader: Arc<dyn UserReader>,
    pub user_service: Arc<UserService>,
    pub jwt: Arc<dyn JwtManager>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl AuthService {
    pub async fn login(&self, email: &str, password: String) -> Result<AuthResult> {
        let email = UserService::email(email)?;
        let (user_id, password_hash) = self.user_reader.credentials(&email).await?;
        self.user_service
            .verify_password(password, password_hash)
            .await?;
        self.user_service.require_active(user_id).await?;
        self.start_session(user_id).await
    }

    pub async fn signup(&self, input: NewUser) -> Result<AuthResult> {
        let user = self.user_service.create(input).await?;
        self.start_session(user.id).await
    }

    pub async fn refresh(&self, token: &str) -> Result<AuthResult> {
        let identity = self.jwt.refresh(token)?;
        self.user_service.require_active(identity.user_id).await?;
        let (tokens, session) = self.jwt.issue(identity)?;
        self.session_repo
            .rotate(session, self.jwt.fingerprint(token))
            .await?;
        Ok(tokens)
    }

    async fn start_session(&self, user_id: Uuid) -> Result<AuthResult> {
        let (tokens, session) = self.jwt.issue(Identity {
            user_id,
            session_id: self.ids.generate(self.clock.now()),
        })?;
        self.session_repo.create(session).await?;
        Ok(tokens)
    }
}
