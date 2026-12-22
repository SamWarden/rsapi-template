use crate::{
    application::{
        auth::{AuthResult, prepare_registration, start_session},
        user::dto::Registration,
    },
    domain::{errors::Result, user::UserService},
    interface::{
        handler::CommandHandler, jwt_manager::JwtManager, password_hasher::PasswordHasher,
        repo::session::SessionRepo, tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct CreateUserHandler {
    pub tx: Arc<dyn TxManager>,
    pub user_service: Arc<UserService>,
    pub password_hasher: Arc<dyn PasswordHasher>,
    pub jwt: Arc<dyn JwtManager>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<Registration> for CreateUserHandler {
    type Output = AuthResult;
    async fn handle(&self, input: Registration) -> Result<AuthResult> {
        let input = prepare_registration(input, self.password_hasher.as_ref()).await?;
        self.tx.begin().await?;
        let user = self.user_service.create(input).await?;
        let auth = start_session(user.id, self.jwt.as_ref(), self.session_repo.as_ref()).await?;
        self.tx.commit().await?;
        tracing::info!(user_id = %user.id, "User registered");
        Ok(auth)
    }
}
