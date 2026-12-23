use crate::{
    application::{
        auth::{AuthResult, AuthService, prepare_registration},
        user::dto::Registration,
    },
    domain::{errors::Result, user::PasswordService},
    interface::{handler::CommandHandler, tx_manager::TxManager},
};
use std::sync::Arc;

pub struct SignupUserHandler {
    pub tx: Arc<dyn TxManager>,
    pub auth_service: Arc<AuthService>,
    pub password_service: Arc<PasswordService>,
}

impl CommandHandler<Registration> for SignupUserHandler {
    type Output = AuthResult;
    async fn handle(&self, input: Registration) -> Result<AuthResult> {
        let input = prepare_registration(input, &self.password_service).await?;
        let auth = self.tx.read_write(self.auth_service.signup(input)).await?;
        tracing::info!(user_id = %auth.identity.user_id, "User registered");
        Ok(auth)
    }
}
